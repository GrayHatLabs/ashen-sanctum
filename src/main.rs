#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
//! ASHEN SANCTUM - SDL2 front end. Renders a 640x360 (desktop) or 640x480
//! (RG35XX H) software framebuffer, scaled to the window.
mod art;
mod art_gen;
mod audio;
mod clockwork;
mod dungeon;
mod game;
mod gfx;
mod inventory;
mod inventor;
mod iso;
mod items;
mod levels;
mod liquid;
mod party;
mod prefab;
mod net;
mod online;
mod lobby_ui;
mod server;
mod menu;
mod mobs;
mod music;
mod render;
mod rng;
mod save;
mod skills;
mod berserker;
mod breakables;
mod reaper;
mod druid;
mod inquisitor;
mod valkyrie;
mod vampire;
mod snapshot;
mod sprites;
mod story;
mod tides;
mod sky;
mod endgame;
mod side;
mod areas;
mod dragon;
mod errands;
mod features;
mod mist;
mod gears;
mod reef;
mod isles;
mod extras;
mod chaos;
mod mapcheck;
mod churnfolk;
mod churnside;
mod binds;
mod help;
mod world;

use game::{Game, Input};
use sdl2::controller::{Axis, Button, GameController};
use sdl2::event::{Event, WindowEvent};
use sdl2::keyboard::Scancode;
use sdl2::mouse::MouseButton;
use sdl2::pixels::{Color, PixelFormatEnum};
use sdl2::rect::Rect;
use std::time::{Duration, Instant};

#[derive(Default)]
struct Keys {
    up: bool,
    down: bool,
    left: bool,
    right: bool,
    cast: bool,
    cast2: bool,
    shift: bool,
    alt: bool,
}

#[derive(Default)]
struct Pad {
    lx: f32,
    ly: f32,
    rx: f32,
    ry: f32,
    dup: bool,
    ddown: bool,
    dleft: bool,
    dright: bool,
    cast: bool,
    cast2: bool,
    rt: bool,
}

/// The remappable pad button an SDL button is (after `by_label`).
fn pad_btn(b: Button) -> Option<binds::PadBtn> {
    use binds::PadBtn as P;
    Some(match b {
        Button::A => P::A,
        Button::B => P::B,
        Button::X => P::X,
        Button::Y => P::Y,
        Button::LeftShoulder => P::L1,
        Button::RightShoulder => P::R1,
        Button::LeftStick => P::L3,
        Button::RightStick => P::R3,
        _ => return None,
    })
}

/// A bound pad button pressed (or released): the skills are held, the rest fire once on the press.
/// `s`: the one-shot presses (switch skill, skill tree, run / walk, healing potion, mana potion, back).
fn pad_press(a: binds::PadAct, down: bool, pad: &mut Pad, s: &mut (&mut bool, &mut bool, &mut bool, &mut bool, &mut bool, &mut bool)) {
    use binds::PadAct as A;
    match a {
        A::Primary => pad.cast = down,
        A::Secondary => pad.cast2 = down,
        _ if !down => {}
        A::NextSkill => *s.0 = true,
        A::SkillTree => *s.1 = true,
        A::Run => *s.2 = true,
        A::HealPotion => *s.3 = true,
        A::ManaPotion => *s.4 = true,
        A::Back => *s.5 = true,
    }
}

/// A stick, with a dead zone round its middle (not per axis): handheld sticks often rest a little off centre, and
/// that used to walk you, or steer every attack, the same way. Below `zone` of a full push it reads as centred.
fn stick(x: f32, y: f32, zone: f32) -> (f32, f32) {
    let m = (x * x + y * y).sqrt();
    if m < zone {
        (0.0, 0.0)
    } else {
        (x, y)
    }
}

/// Android: SDL's Java side (android/) loads libmain.so and calls this, its usual entry point.
#[cfg(target_os = "android")]
#[no_mangle]
pub extern "C" fn SDL_main(_argc: std::os::raw::c_int, _argv: *const *const std::os::raw::c_char) -> std::os::raw::c_int {
    match main() {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("ashen sanctum: {e}");
            1
        }
    }
}

/// Anbernic pads are positional (SDL/Xbox naming): the right face button printed A is SDL `B`,
/// the bottom one printed B is SDL `A`, and X / Y are swapped the same way. On handhelds the
/// bindings follow the printed labels, so A confirms / casts and B goes back / toggles run.
fn by_label(b: Button, handheld: bool) -> Button {
    if !handheld {
        return b;
    }
    match b {
        Button::A => Button::B,
        Button::B => Button::A,
        Button::X => Button::Y,
        Button::Y => Button::X,
        other => other,
    }
}

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().collect();
    // Android (RG477V, Odin 2 on stock firmware): saves in the app's own storage, landscape only, and the
    // Back button doesn't quit the game.
    #[cfg(target_os = "android")]
    {
        if let Ok(p) = sdl2::filesystem::pref_path("GrayHatLabs", "AshenSanctum") {
            std::env::set_var("XDG_DATA_HOME", p);
        }
        sdl2::hint::set("SDL_ANDROID_TRAP_BACK_BUTTON", "1");
        sdl2::hint::set("SDL_IOS_ORIENTATIONS", "LandscapeLeft LandscapeRight");
    }
    // Handhelds: ARM Linux (Anbernic, the Odin 2 on ROCKNIX) and Android. Not an Apple Silicon Mac, which is ARM too.
    let handheld = cfg!(all(target_arch = "aarch64", target_os = "linux")) || cfg!(target_os = "android");
    let tall = args.iter().any(|a| a == "--tall") || (handheld && !args.iter().any(|a| a == "--wide"));
    let seed_arg = args.iter().position(|a| a == "--seed").and_then(|i| args.get(i + 1)).and_then(|s| s.parse::<u64>().ok());
    // --export-music [dir]: write the music loops as WAV files (to listen to them outside the game).
    if let Some(i) = args.iter().position(|a| a == "--export-music") {
        let dir = args.get(i + 1).map(String::as_str).filter(|d| !d.starts_with("--")).unwrap_or("music");
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        for t in music::TRACKS {
            let s = music::render(t);
            let path = format!("{dir}/{}.wav", format!("{t:?}").to_lowercase());
            std::fs::write(&path, music::wav(&s)).map_err(|e| e.to_string())?;
            println!("wrote {path} ({:.0} s)", s.len() as f32 / music::RATE as f32);
        }
        return Ok(());
    }
    if let Some(i) = args.iter().position(|a| a == "--export-catalog") {
        // The level editor's catalog of themes, props, monsters, people, dungeons and overlands.
        let path = args.get(i + 1).map(String::as_str).filter(|d| !d.starts_with("--")).unwrap_or("tools/level-editor/catalog.js");
        match std::fs::write(path, levels::catalog_js(seed_arg.unwrap_or(7))) {
            Ok(()) => println!("wrote the level editor catalog to {path}"),
            Err(e) => {
                eprintln!("catalog export failed: {e}");
                std::process::exit(1);
            }
        }
        return Ok(());
    }
    if let Some(i) = args.iter().position(|a| a == "--export-levels") {
        // Writes every level as JSON for the level editor (generated, or the hand-made one).
        let dir = args.get(i + 1).map(String::as_str).filter(|d| !d.starts_with("--")).unwrap_or("levels");
        let seed = seed_arg.or_else(|| save::read().as_deref().and_then(save::seed_of)).unwrap_or(7);
        match levels::export_all(dir, seed) {
            Ok(n) => println!("wrote {n} levels to {dir}/ (seed {seed})"),
            Err(e) => {
                eprintln!("export failed: {e}");
                std::process::exit(1);
            }
        }
        return Ok(());
    }
    // The login server: no window, no sound (server/mod.rs; Docker runs this).
    if args.iter().any(|a| a == "--server") {
        std::process::exit(server::run(&args));
    }
    if let Some(i) = args.iter().position(|a| a == "--snapshot" || a == "--selftest") {
        let dir = args.get(i + 1).map(String::as_str).filter(|d| !d.starts_with("--"));
        let dir = if args[i] == "--snapshot" { Some(dir.unwrap_or("snapshots")) } else { None };
        if let (Some(d), Some(name)) = (dir, args.iter().position(|a| a == "--prefab").and_then(|j| args.get(j + 1))) {
            std::process::exit(snapshot::prefab_shot(name, d, tall));
        }
        std::process::exit(snapshot::run(dir, tall));
    }
    let sdl = sdl2::init()?;
    let video = sdl.video()?;
    // Handhelds: fit the screen's shape. 4:3 screens (RG35XX: 640x480) get the tall view; 16:9 ones
    // (AYN Odin 2: 1920x1080, Odin 2 Mini: 1280x720) the wide one, which scales up a whole 3x / 2x.
    let forced = args.iter().any(|a| a == "--tall" || a == "--wide");
    let tall = if handheld && !forced {
        match video.desktop_display_mode(0) {
            Ok(m) if m.w > 0 && m.h > 0 => {
                let (w, h) = (m.w.max(m.h), m.w.min(m.h));
                println!("display {}x{}", m.w, m.h);
                (w as f32 / h as f32) < 1.55
            }
            _ => tall,
        }
    } else {
        tall
    };
    let view_h = if tall { gfx::SH_TALL } else { gfx::SH_WIDE };
    let controllers = sdl.game_controller().ok();
    let audio_sys = sdl.audio().ok();
    sdl2::hint::set("SDL_RENDER_SCALE_QUALITY", "0");

    let fullscreen = args.iter().any(|a| a == "--fullscreen") || (handheld && !args.iter().any(|a| a == "--windowed"));
    let mut wb = video.window("Ashen Sanctum", gfx::SW as u32 * 2, view_h as u32 * 2);
    wb.position_centered().resizable();
    if fullscreen {
        wb.fullscreen_desktop();
    }
    let window = wb.build().map_err(|e| e.to_string())?;
    let mut canvas = window.into_canvas().present_vsync().build().map_err(|e| e.to_string())?;
    let tc = canvas.texture_creator();
    let mut tex = tc
        .create_texture_streaming(PixelFormatEnum::ARGB8888, gfx::SW as u32, view_h as u32)
        .map_err(|e| e.to_string())?;
    // The game draws its own cursor.
    sdl.mouse().show_cursor(false);

    let mut pads: Vec<GameController> = Vec::new();
    let mut audio = audio_sys.as_ref().and_then(audio::Audio::open);
    let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(1);
    // --act2: a ready-made level 18 character in Kaldholm, with its own save file
    // (save_act2.txt) so your real character is never touched. --act2 --new starts it over.
    // --act3 / --act4 / --act5 likewise: level 26 in Mournhold, 34 in the Last Escapement, 42 in Brinehollow.
    let test_act = [("--act2", 1), ("--act3", 2), ("--act4", 3), ("--act5", 4), ("--act6", 5), ("--act7", 6)].iter().find(|(f, _)| args.iter().any(|a| a == f)).map(|&(_, n)| n);
    let act2 = test_act.is_some();
    if let Some(n) = test_act {
        save::use_file(&format!("save_act{}.txt", n + 1));
    }
    // The title screen and character select (heroes in heroes/), unless a test flag skips them:
    // --new / --act2 / --vampire / --sorceress / --level use the old single save.txt flow.
    let skip_menu = ["--new", "--act2", "--act3", "--act4", "--act5", "--act6", "--act7", "--vampire", "--sorceress", "--inventor", "--valkyrie", "--berserker", "--reaper", "--druid", "--inquisitor", "--level", "--prefab"].iter().any(|f| args.iter().any(|a| a == f));
    let mut menu: Option<menu::Menu> = if skip_menu { None } else { Some(menu::Menu::new(save::list_heroes())) };
    // Continue the saved character (fresh world from the same seed), unless --new.
    let saved = if menu.is_some() || args.iter().any(|a| a == "--new") { None } else { save::read() };
    let seed = seed_arg.or_else(|| saved.as_deref().and_then(save::seed_of)).unwrap_or(seed);
    // The loading card while the art is unpacked (a few seconds on a handheld: no black screen meanwhile).
    {
        let mut splash = gfx::Screen::new(view_h);
        render::draw_loading(&mut splash, "UNPACKING THE ART");
        // SAFETY: a Vec<u32> is contiguous; ARGB8888 is a native-endian packed u32 format.
        let bytes = unsafe { std::slice::from_raw_parts(splash.px.as_ptr() as *const u8, splash.px.len() * 4) };
        tex.update(None, bytes, gfx::SW as usize * 4).map_err(|e| e.to_string())?;
        for _ in 0..2 {
            canvas.set_draw_color(Color::RGB(0, 0, 0));
            canvas.clear();
            canvas.copy(&tex, None, None)?;
            canvas.present();
        }
    }
    let mut game = Game::new(seed, view_h);
    game.defer_travel = true;
    let mut loaded = false;
    if let Some(text) = saved.as_deref() {
        if save::apply(&mut game, text) {
            game.welcome_back();
            loaded = true;
        }
    }
    // A new character: pick a class (or --vampire / --sorceress on the command line).
    let class_flag = if args.iter().any(|a| a == "--vampire") {
        Some(skills::Class::Vampire)
    } else if args.iter().any(|a| a == "--inventor") {
        Some(skills::Class::Inventor)
    } else if args.iter().any(|a| a == "--valkyrie") {
        Some(skills::Class::Valkyrie)
    } else if args.iter().any(|a| a == "--berserker") {
        Some(skills::Class::Berserker)
    } else if args.iter().any(|a| a == "--reaper") {
        Some(skills::Class::Reaper)
    } else if args.iter().any(|a| a == "--druid") {
        Some(skills::Class::Druid)
    } else if args.iter().any(|a| a == "--inquisitor") {
        Some(skills::Class::Inquisitor)
    } else if args.iter().any(|a| a == "--sorceress") {
        Some(skills::Class::Sorceress)
    } else {
        None
    };
    if !loaded && menu.is_none() {
        match class_flag {
            Some(c) => game.set_class(c),
            None if !act2 => game.choose = Some(0),
            None => {}
        }
    }
    // Typing (hero names) from a keyboard. Not on Android: there it raises the on-screen keyboard over the
    // game; the pad's name entry works as on the other handhelds.
    if cfg!(target_os = "android") {
        video.text_input().stop();
    } else {
        video.text_input().start();
    }
    let (mut typed, mut backspace) = (String::new(), false);
    let mut wheel = 0i32;
    let mut menu_out: Option<menu::MenuOut> = None;
    if let (Some(n), false) = (test_act, loaded) {
        game.act_start(n);
        save::write(&game);
    }
    // --level <name>: jump straight into a level to test it (e.g. bone_crypt_floor1).
    if let Some(name) = args.iter().position(|a| a == "--level").and_then(|i| args.get(i + 1)) {
        match levels::id_from_name(name) {
            Some(id) => game.debug_goto(id),
            None => eprintln!("--level: unknown level {name:?} (try overworld, bone_crypt_floor1, ...)"),
        }
    }
    // --prefab <name>: test a prefab (prefabs/<name>.json): it fills every dungeon room it fits, and you start
    // beside the first one.
    if let Some(name) = args.iter().position(|a| a == "--prefab").and_then(|i| args.get(i + 1)) {
        match prefab::force(name) {
            Ok(()) => {
                let themes: Vec<world::Theme> = prefab::all().iter().find(|p| &p.name == name).map(|p| p.themes.clone()).unwrap_or_default();
                if !game.debug_goto_prefab(|t| themes.is_empty() || themes.contains(&t)) {
                    eprintln!("--prefab: {name} didn't fit any dungeon room");
                }
            }
            Err(e) => eprintln!("--prefab: {e}"),
        }
    }
    if args.iter().any(|a| a == "--cheats") {
        game.say("CHEATS ON: F9 = CHAR LEVEL, F10 = LOOT".into());
    }
    let mut scr = gfx::Screen::new(view_h);
    let mut keys = Keys::default();
    let mut pad = Pad::default();
    let mut inp = Input::default();
    let mut dst = Rect::new(0, 0, 1, 1);
    let mut events = sdl.event_pump()?;
    let step = Duration::from_micros(16_667);
    let mut last = Instant::now();
    let mut acc = Duration::ZERO;
    let mut back_held = false;
    // L2 opens the skill tree (on the press, not while it's held).
    let mut l2_held = false;
    // One-shot presses, cleared after each simulated tick.
    let (mut confirm, mut pot_hp, mut pot_mp, mut map, mut run_toggle, mut cancel) = (false, false, false, false, false, false);
    let (mut skills_key, mut cycle, mut slot): (bool, bool, Option<u8>) = (false, false, None);
    let mut inv_key = false;
    let (mut eat_key, mut quit_ask, mut help_key, mut back_key) = (false, false, false, false);
    let mut scroll_key = false;
    binds::load();
    let mut r2_held = false;
    game::HANDHELD.store(handheld, std::sync::atomic::Ordering::Relaxed);
    let cheats = args.iter().any(|a| a == "--cheats");
    // Online play (online.rs): --host [port] / --join ADDRESS, started once a hero is in play.
    let mut online_ask = online::Ask::from_args(&args);
    let mut session: Option<online::Session> = None;
    // A chat line being typed (online only).
    let mut chat_line: Option<String> = None;
    // The login server's screens (lobby_ui.rs), and whether they're up.
    let mut lobby: Option<lobby_ui::LobbyUi> = None;
    let mut lobby_up = false;
    let (mut cheat_level, mut cheat_loot) = (false, false);
    let mut back_down: Option<Instant> = None;

    'main: loop {
        for ev in events.poll_iter() {
            match ev {
                Event::Quit { .. } => break 'main,
                Event::KeyDown { scancode: Some(sc), repeat, .. } => {
                    use Scancode::*;
                    match sc {
                        W | Up => keys.up = true,
                        S | Down => keys.down = true,
                        A | Left => keys.left = true,
                        D | Right => keys.right = true,
                        F => keys.cast = true,
                        Space => keys.cast2 = true,
                        K if !repeat => skills_key = true,
                        G if !repeat => eat_key = true,
                        H | F1 if !repeat => help_key = true,
                        T if !repeat => scroll_key = true,
                        LAlt | RAlt => keys.alt = true,
                        I | C if !repeat => inv_key = true,
                        N if !repeat => {
                            if let Some(a) = audio.as_mut() {
                                let on = a.toggle_music();
                                game.say(if on { "MUSIC ON (N)".into() } else { "MUSIC OFF (N)".into() });
                            }
                        }
                        F9 if cheats => cheat_level = true,
                        F10 if cheats && !repeat => cheat_loot = true,
                        Num1 | Num2 | Num3 | Num4 if !repeat => {
                            slot = Some(match sc {
                                Num1 => 0,
                                Num2 => 1,
                                Num3 => 2,
                                _ => 3,
                            })
                        }
                        R if !repeat => run_toggle = true,
                        LShift | RShift => keys.shift = true,
                        Return | KpEnter if !repeat => confirm = true,
                        Q if !repeat => pot_hp = true,
                        E if !repeat => pot_mp = true,
                        Tab | M if !repeat => map = true,
                        Escape if !repeat => cancel = true,
                        Backspace | Delete => backspace = true,
                        _ => {}
                    }
                }
                Event::TextInput { text, .. } => typed.push_str(&text),
                Event::KeyUp { scancode: Some(sc), .. } => {
                    use Scancode::*;
                    match sc {
                        W | Up => keys.up = false,
                        S | Down => keys.down = false,
                        A | Left => keys.left = false,
                        D | Right => keys.right = false,
                        F => keys.cast = false,
                        Space => keys.cast2 = false,
                        LShift | RShift => keys.shift = false,
                        LAlt | RAlt => keys.alt = false,
                        _ => {}
                    }
                }
                Event::MouseWheel { y, .. } => wheel += y,
                Event::MouseMotion { x, y, .. } => {
                    if !handheld {
                        inp.mouse = Some(to_fb(x, y, dst, view_h, &canvas));
                    }
                }
                Event::MouseButtonDown { mouse_btn, x, y, .. } => {
                    inp.mouse = Some(to_fb(x, y, dst, view_h, &canvas));
                    match mouse_btn {
                        MouseButton::Left => inp.lmb = true,
                        MouseButton::Right => inp.rmb = true,
                        _ => {}
                    }
                }
                Event::MouseButtonUp { mouse_btn, .. } => match mouse_btn {
                    MouseButton::Left => inp.lmb = false,
                    MouseButton::Right => inp.rmb = false,
                    _ => {}
                },
                Event::ControllerDeviceAdded { which, .. } => {
                    if let Some(c) = controllers.as_ref().and_then(|g| g.open(which).ok()) {
                        pads.push(c);
                    }
                }
                Event::ControllerButtonDown { button, .. } => {
                    let button = by_label(button, handheld);
                    match button {
                        Button::Back => {
                            back_held = true;
                            back_down = Some(Instant::now());
                        }
                        // SELECT + START quits (the usual handheld hotkey).
                        Button::Start if back_held => quit_ask = true,
                        // START confirms in conversations / after death, and opens the inventory otherwise.
                        Button::Start => {
                            confirm = true;
                            inv_key = true;
                        }
                        Button::DPadUp => pad.dup = true,
                        Button::DPadDown => pad.ddown = true,
                        Button::DPadLeft => pad.dleft = true,
                        Button::DPadRight => pad.dright = true,
                        // Everything else does what the bindings say (binds.rs; HELP > GAMEPAD BUTTONS).
                        other => {
                            if let Some(a) = pad_btn(other).and_then(binds::get) {
                                let s = &mut (&mut cycle, &mut skills_key, &mut run_toggle, &mut pot_hp, &mut pot_mp, &mut back_key);
                                pad_press(a, true, &mut pad, s);
                            }
                        }
                    }
                    if !handheld {
                        inp.mouse = None; // pad in use: stop steering by the mouse cursor
                    }
                }
                Event::ControllerButtonUp { button, .. } => match by_label(button, handheld) {
                    // SELECT tapped: the map; held: eat from the food bag / drink from the blood vial (the skill tree
                    // is on L2 and the stick clicks). SELECT + START asks whether to quit.
                    Button::Back => {
                        back_held = false;
                        if back_down.map_or(false, |t| t.elapsed() > Duration::from_millis(400)) {
                            eat_key = true;
                        } else {
                            map = true;
                        }
                    }
                    Button::DPadUp => pad.dup = false,
                    Button::DPadDown => pad.ddown = false,
                    Button::DPadLeft => pad.dleft = false,
                    Button::DPadRight => pad.dright = false,
                    other => {
                        if let Some(a) = pad_btn(other).and_then(binds::get) {
                            let s = &mut (&mut cycle, &mut skills_key, &mut run_toggle, &mut pot_hp, &mut pot_mp, &mut back_key);
                            pad_press(a, false, &mut pad, s);
                        }
                    }
                },
                Event::ControllerAxisMotion { axis, value, .. } => match axis {
                    Axis::LeftX => pad.lx = value as f32 / 32767.0,
                    Axis::LeftY => pad.ly = value as f32 / 32767.0,
                    Axis::RightX => pad.rx = value as f32 / 32767.0,
                    Axis::RightY => pad.ry = value as f32 / 32767.0,
                    // The triggers press and release like buttons, by the bindings (L2: the skill tree, R2: the
                    // main skill, out of the box).
                    Axis::TriggerRight | Axis::TriggerLeft => {
                        let down = value > 12000;
                        let (held, b) = if axis == Axis::TriggerLeft { (&mut l2_held, binds::PadBtn::L2) } else { (&mut r2_held, binds::PadBtn::R2) };
                        if down != *held {
                            *held = down;
                            if let Some(a) = binds::get(b) {
                                let s = &mut (&mut cycle, &mut skills_key, &mut run_toggle, &mut pot_hp, &mut pot_mp, &mut back_key);
                                pad_press(a, down, &mut pad, s);
                            }
                        }
                    }
                },
                Event::Window { win_event: WindowEvent::FocusLost, .. } => {
                    keys = Keys::default();
                    pad = Pad::default();
                    inp.lmb = false;
                    inp.rmb = false;
                }
                _ => {}
            }
        }

        let b = |v: bool| if v { 1.0 } else { 0.0 };
        let kx = b(keys.right || pad.dright) - b(keys.left || pad.dleft);
        let ky = b(keys.down || pad.ddown) - b(keys.up || pad.dup);
        // The left stick moves only past 30% of a full push (measured round the middle, like the right stick): a
        // stick resting off centre no longer walks you one way.
        let (mx, my) = stick(pad.lx, pad.ly, 0.3);
        inp.move_x = if mx != 0.0 || my != 0.0 { mx } else { kx };
        inp.move_y = if mx != 0.0 || my != 0.0 { my } else { ky };
        // The right stick aims only when clearly pushed (45%), and casts by itself only when pushed nearly all the
        // way (80%): a stick resting off centre no longer steers every attack one way.
        let (ax, ay) = stick(pad.rx, pad.ry, 0.45);
        inp.aim_x = ax;
        inp.aim_y = ay;
        let aim_cast = ax * ax + ay * ay > 0.8 * 0.8;
        inp.cast = keys.cast || pad.cast || pad.rt || aim_cast;
        inp.cast2 = keys.cast2 || pad.cast2;
        inp.stand = keys.shift;
        inp.show_loot = keys.alt;

        let now = Instant::now();
        acc += (now - last).min(Duration::from_millis(100));
        last = now;
        while acc >= step {
            inp.confirm = confirm;
            inp.potion_hp = pot_hp;
            inp.potion_mp = pot_mp;
            inp.map = map;
            inp.run_toggle = run_toggle;
            inp.cancel = cancel;
            inp.eat = eat_key;
            inp.quit_ask = quit_ask;
            inp.help = help_key;
            inp.back = back_key;
            inp.scroll = scroll_key;
            inp.skills = skills_key;
            inp.inv = inv_key;
            inp.typed = std::mem::take(&mut typed);
            inp.backspace = backspace;
            inp.wheel = wheel;
            inp.cheat_level = cheat_level;
            inp.cheat_loot = cheat_loot;
            inp.cycle = cycle;
            inp.slot = slot;
            if lobby_up {
                match lobby.as_mut().and_then(|l| l.update(&inp)) {
                    Some(lobby_ui::LobbyOut::Back) => {
                        (lobby, lobby_up) = (None, false);
                        menu = Some(menu::Menu::new(save::list_heroes()));
                    }
                    Some(lobby_ui::LobbyOut::Play(link, again)) => {
                        lobby_up = false;
                        game = Game::new(seed, view_h);
                        game.say(format!("JOINED {}'S GAME", link.host_name));
                        session = Some(online::Session::Server { joined: online::Joined::new(link).reconnecting(again) });
                    }
                    None => {}
                }
            } else {
            match menu.as_mut() {
                Some(m) => {
                    if let Some(out) = m.update(&inp) {
                        menu_out = Some(out);
                    }
                }
                None => {
                    if session.is_none() && online_ask.wanted() {
                        session = online::start(&mut online_ask, &mut game);
                    }
                    let inp = online::chat_keys(&mut chat_line, &mut session, &mut game, &inp);
                    online::step(&mut session, &mut game, &inp);
                    // Out of a server game: back to its screens (logged in again).
                    if session.is_none() {
                        if let Some(l) = lobby.as_mut() {
                            l.back_from_game();
                            lobby_up = true;
                        }
                    }
                }
            }
            }
            backspace = false;
            wheel = 0;
            confirm = false;
            eat_key = false;
            quit_ask = false;
            help_key = false;
            back_key = false;
            scroll_key = false;
            pot_hp = false;
            pot_mp = false;
            map = false;
            run_toggle = false;
            cancel = false;
            skills_key = false;
            inv_key = false;
            cheat_level = false;
            cheat_loot = false;
            cycle = false;
            slot = None;
            // The pad rumbles with the big moments: hurt (short and light), a boom (strong), a level gained.
            if binds::rumble() && !pads.is_empty() {
                let r = if game.sfx.contains(&game::Sfx::Boom) {
                    Some((0xC000, 0x8000, 260))
                } else if game.sfx.contains(&game::Sfx::Hurt) {
                    Some((0x6000, 0x3000, 110))
                } else if game.level_up_t > 2.45 {
                    Some((0x4000, 0x9000, 300))
                } else {
                    None
                };
                if let Some((lo, hi, ms)) = r {
                    for p in pads.iter_mut() {
                        let _ = p.set_rumble(lo, hi, ms);
                    }
                }
            }
            for s in game.sfx.drain(..) {
                if let Some(a) = audio.as_mut() {
                    a.play(s);
                }
            }
            acc -= step;
        }

        // What the front end asked for: continue a hero, start a new one, music, quit.
        match menu_out.take() {
            Some(menu::MenuOut::Load(slot)) => {
                save::use_hero(&slot);
                let text = save::read().unwrap_or_default();
                let seed = save::seed_of(&text).unwrap_or(seed);
                game = Game::new(seed, view_h);
                game.defer_travel = true;
                if save::apply(&mut game, &text) {
                    game.welcome_back();
                }
                menu = None;
            }
            Some(menu::MenuOut::New(class, name, hardcore)) => {
                let slot = save::new_slot(&name);
                save::use_hero(&slot);
                let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(1);
                game = Game::new(seed, view_h);
                game.defer_travel = true;
                game.set_class(class);
                game.hero_name = name;
                game.hardcore = hardcore;
                game.offer_guide = true;
                save::write(&game);
                menu = None;
            }
            Some(menu::MenuOut::ToggleMusic) => {
                if let Some(a) = audio.as_mut() {
                    a.toggle_music();
                }
            }
            Some(menu::MenuOut::Quit) => break 'main,
            Some(menu::MenuOut::Probe(addr)) => {
                if let Some(m) = menu.as_mut() {
                    match net::client::probe(&addr, &save::dir()) {
                        Ok(None) => {
                            online_ask = m.join_ask();
                            m.online_ready();
                        }
                        Ok(Some(fp)) => m.ask_trust(addr, fp),
                        Err(net::client::JoinError::Changed(_)) => m.tell("THE HOST'S KEY HAS CHANGED: NOT JOINING"),
                        Err(net::client::JoinError::Refused(w)) | Err(net::client::JoinError::Unreachable(w)) => m.tell(&format!("COULDN'T REACH IT: {w}")),
                        Err(net::client::JoinError::Unknown(_)) => m.tell("COULDN'T REACH IT"),
                    }
                }
            }
            Some(menu::MenuOut::Trust(addr, fp)) => {
                if let (Some(m), Some(key)) = (menu.as_mut(), net::client::key_for(&addr)) {
                    if net::tls::trust(&save::dir(), &key, &fp).is_ok() {
                        online_ask = m.join_ask();
                        m.online_ready();
                    } else {
                        m.tell("COULDN'T SAVE THE HOST'S KEY");
                    }
                }
            }
            Some(menu::MenuOut::Server) => {
                menu = None;
                lobby = Some(lobby_ui::LobbyUi::new(String::new()));
                lobby_up = true;
            }
            Some(menu::MenuOut::Online(ask)) => {
                online_ask = ask;
                if let Some(m) = menu.as_mut() {
                    m.online_ready();
                }
            }
            None => {}
        }
        if let Some(a) = audio.as_mut() {
            a.set_music(if menu.is_some() { music::Track::Town } else { game.music_track() });
        }
        if !online::may_save(&session) {
            // Joined: the world on screen is the host's. Leaving puts yours back.
            game.save_due = false;
            if game.exit || game.quit {
                online::leave(&mut session, &mut game, "LEFT THE GAME");
            }
        }
        if game.save_due && menu.is_none() {
            game.save_due = false;
            save::write(&game);
        }
        if game.exit {
            save::write(&game);
            break 'main;
        }
        if game.quit {
            if skip_menu {
                break 'main;
            }
            // Esc in game: save, and back to the character select screen.
            save::write(&game);
            game.quit = false;
            menu = Some(menu::Menu::at_heroes(save::list_heroes()));
        }
        match menu.as_mut() {
            Some(m) => m.draw(&mut scr, &game.art),
            None if lobby_up => {
                if let Some(l) = lobby.as_mut() {
                    l.draw(&mut scr, &game.art);
                }
            }
            None if !online::may_save(&session) => {
                // Joined: the host's world is drawn. If something it sent can't be drawn, leave rather than crash.
                let drew = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| game.draw(&mut scr))).is_ok();
                if !drew {
                    online::leave(&mut session, &mut game, "THE HOST SENT SOMETHING THAT COULDN'T BE SHOWN. LEFT THE GAME");
                }
            }
            None => game.draw(&mut scr),
        }
        if menu.is_none() && !lobby_up {
            online::draw_chat(&mut scr, &game, &chat_line);
        }
        if let (Some(m), false) = (inp.mouse, handheld) {
            draw_cursor(&mut scr, m.0, m.1);
        }
        // SAFETY: a Vec<u32> is contiguous; ARGB8888 is a native-endian packed u32 format.
        let bytes = unsafe { std::slice::from_raw_parts(scr.px.as_ptr() as *const u8, scr.px.len() * 4) };
        tex.update(None, bytes, gfx::SW as usize * 4).map_err(|e| e.to_string())?;
        canvas.set_draw_color(Color::RGB(0, 0, 0));
        canvas.clear();
        let (ww, wh) = canvas.output_size()?;
        let (gw, gh) = (gfx::SW as u32, view_h as u32);
        // Whole-number scaling keeps the pixels crisp, but not at any cost: if it would leave much of the
        // screen empty (an Android window with its system bars showing, say), scale to fit instead.
        let s = (ww / gw).min(wh / gh);
        let f = (ww as f32 / gw as f32).min(wh as f32 / gh as f32);
        let (dw, dh) = if s >= 1 && f - (s as f32) < 0.3 {
            (gw * s, gh * s)
        } else {
            ((gw as f32 * f) as u32, (gh as f32 * f) as u32)
        };
        dst = Rect::new(((ww - dw) / 2) as i32, ((wh - dh) / 2) as i32, dw.max(1), dh.max(1));
        canvas.copy(&tex, None, Some(dst))?;
        canvas.present();
        if acc < step {
            std::thread::sleep(Duration::from_millis(1));
        }
    }
    if !online::may_save(&session) {
        online::leave(&mut session, &mut game, "LEFT THE GAME");
    }
    drop(session);
    if menu.is_none() {
        save::write(&game);
    }
    Ok(())
}

/// Window coordinates -> framebuffer pixels (accounts for HiDPI output scaling).
fn to_fb(x: i32, y: i32, dst: Rect, view_h: i32, canvas: &sdl2::render::Canvas<sdl2::video::Window>) -> (i32, i32) {
    let (ww, _) = canvas.window().size();
    let (ow, _) = canvas.output_size().unwrap_or((ww, 0));
    let k = ow as f32 / ww.max(1) as f32;
    let (x, y) = (x as f32 * k, y as f32 * k);
    let fx = (x - dst.x() as f32) / dst.width() as f32 * gfx::SW as f32;
    let fy = (y - dst.y() as f32) / dst.height() as f32 * view_h as f32;
    (fx as i32, fy as i32)
}

fn draw_cursor(scr: &mut gfx::Screen, x: i32, y: i32) {
    // Small gauntlet-style arrow.
    for i in 0..9 {
        scr.fill(x, y + i, i.min(6) + 1, 1, gfx::BLACK);
    }
    for i in 1..7 {
        scr.fill(x + 1, y + i + 1, (i - 1).min(4), 1, gfx::rgb(0xd8b878));
    }
}

#[cfg(test)]
mod stick_tests {
    #[test]
    fn a_resting_stick_doesnt_aim() {
        // A stick resting 30% off centre on both axes (a common handheld): not aiming.
        assert_eq!(super::stick(0.3, 0.3, 0.45), (0.0, 0.0));
        // Pushed: aims where it's pushed.
        assert_eq!(super::stick(0.7, 0.0, 0.45), (0.7, 0.0));
        // A movement stick resting 20% off centre: not walking.
        assert_eq!(super::stick(0.2, -0.15, 0.3), (0.0, 0.0));
    }
}
