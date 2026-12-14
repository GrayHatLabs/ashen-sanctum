//! Headless verification. `--snapshot <dir>` plays a scripted bot, writes BMP frames, then
//! stages one frame per area (town, wilds, each dungeon, each boss, dialogue, victory);
//! `--selftest` lets the bot play for six minutes and checks invariants.
use crate::game::{Game, Input, State};
use crate::gfx::{Screen, SH_TALL, SH_WIDE};
use crate::story::Role;
use crate::world::{LevelId, DUNGEONS};

fn write_bmp(path: &str, scr: &Screen) -> std::io::Result<()> {
    let (w, h) = (scr.w as u32, scr.h as u32);
    let row = w * 3;
    let pad = (4 - row % 4) % 4;
    let size = 54 + (row + pad) * h;
    let mut b = Vec::with_capacity(size as usize);
    b.extend_from_slice(b"BM");
    b.extend_from_slice(&size.to_le_bytes());
    b.extend_from_slice(&[0; 4]);
    b.extend_from_slice(&54u32.to_le_bytes());
    b.extend_from_slice(&40u32.to_le_bytes());
    b.extend_from_slice(&(w as i32).to_le_bytes());
    b.extend_from_slice(&(h as i32).to_le_bytes());
    b.extend_from_slice(&1u16.to_le_bytes());
    b.extend_from_slice(&24u16.to_le_bytes());
    b.extend_from_slice(&[0; 24]);
    for y in (0..h).rev() {
        for x in 0..w {
            let c = scr.px[(y * w + x) as usize];
            b.extend_from_slice(&[(c & 0xFF) as u8, ((c >> 8) & 0xFF) as u8, ((c >> 16) & 0xFF) as u8]);
        }
        b.extend(std::iter::repeat(0).take(pad as usize));
    }
    std::fs::write(path, b)
}

/// A bot that plays the game: talks to the elder, fights what it sees, eats when hungry,
/// and otherwise heads for the next stairs or dungeon. Paths are cached between ticks.
struct Bot {
    path: Vec<(f32, f32)>,
    goal: (f32, f32),
    repath: u32,
    /// The last reachability check: (spot, reachable, valid until tick).
    reach_cache: ((i32, i32), bool, u32),
    /// Attacks that stop landing: (hits when last checked, tick of the last landed hit, close in until tick).
    whiff: (u32, u32, u32),
}

/// A co-op test ally (party.rs): keeps up with the leader, fights what's near, drinks and eats.
fn ally_act(bot: &mut Bot, g: &Game, t: u32, leader: (f32, f32)) -> Input {
    let mut inp = Input::default();
    if g.state != State::Playing {
        return inp;
    }
    // Talked to someone in passing (the cast button talks in town): walk on.
    if g.dialog.is_some() {
        inp.back = true;
        return inp;
    }
    inp.potion_hp = g.p.hp / g.p.max_hp < 0.4 && t % 30 == 0;
    inp.potion_mp = g.p.mana < 6.0 && t % 30 == 0;
    if g.p.food < 45.0 && t % 30 == 0 && (g.bag_meals() > 0 || g.p.vial >= 1.0) {
        inp.eat = true;
        return inp;
    }
    let far = ((leader.0 - g.p.x).powi(2) + (leader.1 - g.p.y).powi(2)).sqrt();
    if far > 7.0 {
        bot.steer(g, t, leader, &mut inp);
        return inp;
    }
    if let Some((_, _, dist, visible)) = g.bot_target() {
        if visible && dist < 9.0 && !g.in_safe(g.p.x, g.p.y) {
            if t % 3 == 0 {
                inp.cast2 = true;
            } else {
                inp.cast = true;
            }
            inp.cycle = t % 150 == 0;
            return inp;
        }
    }
    if far > 2.5 {
        bot.steer(g, t, leader, &mut inp);
    }
    inp
}

impl Bot {
    fn steer(&mut self, g: &Game, t: u32, goal: (f32, f32), inp: &mut Input) {
        let moved = (goal.0 - self.goal.0).abs() + (goal.1 - self.goal.1).abs() > 1.5;
        if moved || t >= self.repath || self.path.is_empty() {
            self.path = g.bot_path(goal.0, goal.1).unwrap_or_default();
            self.goal = goal;
            self.repath = t + 45;
        }
        while let Some(&(nx, ny)) = self.path.first() {
            if (nx - g.p.x).powi(2) + (ny - g.p.y).powi(2) < 0.2 {
                self.path.remove(0);
            } else {
                break;
            }
        }
        let (nx, ny) = self.path.first().copied().unwrap_or(goal);
        let (sx, sy) = crate::iso::to_screen(nx - g.p.x, ny - g.p.y);
        let l = (sx * sx + sy * sy).sqrt().max(0.01);
        inp.move_x = sx / l;
        inp.move_y = sy / l;
    }

    /// Is there a path to this spot? (Checked at most twice a second per spot, it's not cheap.)
    fn path_ok(&mut self, g: &Game, t: u32, to: (f32, f32)) -> bool {
        let key = ((to.0 * 2.0) as i32, (to.1 * 2.0) as i32);
        if self.reach_cache.0 == key && t < self.reach_cache.2 {
            return self.reach_cache.1;
        }
        let ok = g.bot_path(to.0, to.1).is_some();
        self.reach_cache = (key, ok, t + 30);
        ok
    }

    fn act(&mut self, g: &Game, t: u32) -> Input {
        let mut inp = Input::default();
        let hp = g.p.hp / g.p.max_hp;
        inp.potion_hp = hp < 0.4 && t % 30 == 0;
        inp.potion_mp = g.p.mana < 6.0 && t % 30 == 0;
        if matches!(g.state, State::Dead(_) | State::Victory(_)) {
            inp.confirm = t % 60 == 0;
            return inp;
        }
        if let Some(d) = g.dialog.as_ref() {
            // Waypoints: travel when one is closer to where it's going; otherwise walk (cancel the menu).
            if d.name == "WAYPOINT" {
                let want = g.bot_waypoint_goal().and_then(|l| d.options.iter().position(|o| o.1 == crate::story::Act::Travel(l)));
                match want {
                    Some(i) if d.sel < i => inp.move_y = if t % 2 == 0 { 1.0 } else { 0.0 },
                    Some(i) if d.sel > i => inp.move_y = if t % 2 == 0 { -1.0 } else { 0.0 },
                    Some(_) => inp.confirm = t % 4 == 0,
                    None => inp.cancel = t % 20 == 0,
                }
            } else {
                inp.confirm = t % 20 == 0;
            }
            return inp;
        }
        // The act's story-giver first, and again with all three herald tokens.
        if let Some(role) = g.bot_story_npc() {
            if let Some((ex, ey)) = g.bot_npc(role) {
                // Step right up, so it's them (not a villager beside them) you talk to.
                let d2 = (ex - g.p.x).powi(2) + (ey - g.p.y).powi(2);
                if d2 < 2.0 && g.nearest_npc_role(1.8) == Some(role) {
                    inp.confirm = t % 10 == 0;
                } else {
                    self.steer(g, t, (ex, ey), &mut inp);
                }
                return inp;
            }
        }
        if let Some(tk) = g.bot_token() {
            // A boss's token first.
            self.steer(g, t, tk, &mut inp);
            return inp;
        }
        // Hungry (or thirsty): eat from the food bag / drink from the vial (the bag's meals don't eat themselves).
        if g.p.food < 45.0 && t % 30 == 0 && (g.bag_meals() > 0 || g.p.vial >= 1.0) {
            inp.eat = true;
            return inp;
        }
        // (The vampire feeds on blood, not bread: walking onto food she can't eat pinned her among clockwork.)
        if g.p.food < 40.0 && g.p.skills.class != crate::skills::Class::Vampire {
            if let Some(f) = g.bot_food() {
                self.steer(g, t, f, &mut inp);
                return inp;
            }
        }
        if let Some((mx, my, dist, visible)) = g.bot_target() {
            // Nothing has landed for 3 s (shooting a wall corner, a whip just short): step in for a moment.
            let landed = g.stats.hits + g.stats.dealt;
            if landed != self.whiff.0 {
                self.whiff = (landed, t, self.whiff.2);
            } else if t > self.whiff.1 + 180 && t > self.whiff.2 + 60 {
                self.whiff = (landed, t, t + 60);
            }
            // (Out in the open too, when it's close: a wolf held up behind a fence once froze the bot for minutes.)
            if t < self.whiff.2 && dist > 1.2 && (!g.level.overland() || dist < 9.0) && self.path_ok(g, t, (mx, my)) {
                self.steer(g, t, (mx, my), &mut inp);
                inp.cast = t % 2 == 0;
                return inp;
            }
            if visible && dist < 9.0 && !g.in_safe(g.p.x, g.p.y) {
                // Every third press uses the secondary skill, and it cycles through all she knows.
                if t % 3 == 0 {
                    inp.cast2 = true;
                } else {
                    inp.cast = true;
                }
                inp.cycle = t % 150 == 0;
                // Back off when something is in melee range.
                if dist < 1.6 {
                    let (sx, sy) = crate::iso::to_screen(g.p.x - mx, g.p.y - my);
                    let l = (sx * sx + sy * sy).sqrt().max(0.01);
                    inp.cast = t % 40 < 20;
                    inp.move_x = sx / l;
                    inp.move_y = sy / l;
                }
                return inp;
            }
            // Bosses are worth walking to; everything else only if it's right there.
            let boss_near = g.boss_alive_near(16.0);
            // Only if there's a way there (a lurker behind a wall in the Midnight Trench used to pin the bot
            // against the wall while the boss waited out of sight).
            if boss_near && !g.level.overland() {
                if let Some(b) = g.bot_boss() {
                    self.steer(g, t, b, &mut inp);
                    return inp;
                }
            }
            if dist < 6.0 && !g.level.overland() && self.path_ok(g, t, (mx, my)) {
                self.steer(g, t, (mx, my), &mut inp);
                return inp;
            }
        }
        // Outdoors: touch this area's waypoint (they're near where you come in), and take one that's closer
        // to where it's going.
        let ((wx, wy), known) = g.bot_waypoint();
        let near_wp = (wx - g.p.x).powi(2) + (wy - g.p.y).powi(2) < 144.0;
        if g.level.overland() && ((!known && near_wp) || g.bot_waypoint_goal().is_some()) {
            self.steer(g, t, (wx, wy), &mut inp);
            return inp;
        }
        if let Some(p) = g.bot_portal() {
            self.steer(g, t, p, &mut inp);
        } else if let Some(b) = g.bot_boss() {
            // The last floor: go and find the boss.
            self.steer(g, t, b, &mut inp);
        }
        inp
    }
}

/// The balance benchmark: in the first dungeon of the act, (1) 20 s against a dummy that never fights back
/// (damage per second), then (2) a pack of eight of that act's monsters at full strength (time to clear,
/// damage taken, deaths). The bot fights both, the same way it plays.
fn bench(g: &mut Game) {
    use crate::mobs::{Kind, Mob, MobState};
    let act = g.level.act();
    let k = crate::world::DUNGEONS.iter().position(|d| d.act == act).unwrap_or(0);
    let def = &crate::world::DUNGEONS[k];
    g.debug_goto(LevelId::Dungeon(k, 0));
    g.banner_t = 0.0;
    let mut bot = Bot { path: vec![], goal: (0.0, 0.0), repath: 0, reach_cache: ((i32::MIN, 0), false, 0), whiff: (0, 0, 0) };
    // A clear spot with room around it.
    let (px, py) = (g.p.x, g.p.y);
    let open = |g: &Game, x: f32, y: f32| !g.d.blocked(x, y, 0.5);
    let spot = |g: &Game, r: f32, n: usize| -> Vec<(f32, f32)> {
        (0..n).map(|i| {
            let a = i as f32 / n as f32 * std::f32::consts::TAU;
            (1..=8).map(|s| (px + a.cos() * r * s as f32 / 8.0, py + a.sin() * r * s as f32 / 8.0)).filter(|&(x, y)| open(g, x, y)).last().unwrap_or((px + 1.0, py))
        }).collect()
    };
    // (1) the dummy
    g.mobs.clear();
    let d = spot(g, 3.0, 1)[0];
    let mut m = Mob::new(Kind::Sentinel, d.0, d.1, def.tier, &mut g.rng);
    m.max_hp = 1e9;
    m.hp = 1e9;
    m.dmg = (0.0, 0.0);
    m.speed = 0.0;
    m.state = MobState::Chase;
    // A boss can't be charmed onto your side (the vampire's Mesmerize would make it unhittable).
    m.boss = true;
    g.mobs.push(m);
    let god = g.p.max_hp;
    for t in 0..1200 {
        let inp = bot.act(g, t);
        g.update(&inp);
        g.sfx.clear();
        g.p.hp = god;
    }
    let dealt = 1e9 - g.mobs.iter().find(|m| m.kind == Kind::Sentinel && m.max_hp > 1e8).map_or(1e9, |m| m.hp);
    let charmed = g.mobs.iter().any(|m| m.kind == Kind::Sentinel && m.charm > 0.0);
    let (casts, hits) = (g.stats.casts, g.stats.hits);
    let dps = dealt / 20.0;
    // (2) the pack
    (g.p.x, g.p.y) = (px, py);
    g.p.hp = g.p.max_hp;
    g.p.mana = g.p.max_mana;
    g.mobs.clear();
    g.shots.clear();
    g.hazards.clear();
    let deaths0 = g.stats.deaths;
    let taken0 = g.stats.damage_taken;
    for (i, &(x, y)) in spot(g, 5.0, 8).iter().enumerate() {
        let kind = def.monsters[i % def.monsters.len()];
        let mut m = Mob::new(kind, x, y, def.tier, &mut g.rng);
        m.state = MobState::Chase;
        g.mobs.push(m);
    }
    let mut cleared = None;
    for t in 0..3600 {
        let inp = bot.act(g, t);
        g.update(&inp);
        g.sfx.clear();
        if g.mobs.iter().all(|m| !m.alive() || m.charm > 0.0) {
            cleared = Some(t as f32 / 60.0);
            break;
        }
    }
    println!(
        "bench act{} {:<10} clvl={} life={} dps={:.0} pack_clear={} pack_taken={:.0} pack_deaths={} dummy_casts={casts} dummy_hits={hits}{}",
        act + 1,
        g.p.skills.class.key(),
        g.p.clvl,
        g.p.max_hp as i32,
        dps,
        cleared.map_or("60+".to_string(), |s| format!("{s:.1}s")),
        g.stats.damage_taken - taken0,
        g.stats.deaths - deaths0,
        if charmed { " (dummy charmed)" } else { "" }
    );
}

/// A rival duel or an arena run for the bot (extras.rs balance): prints one line.
fn trial(g: &mut Game, kind: &str) {
    let act = g.level.act();
    let mut bot = Bot { path: vec![], goal: (0.0, 0.0), repath: 0, reach_cache: ((i32::MIN, 0), false, 0), whiff: (0, 0, 0) };
    let class = g.p.skills.class.key();
    let arena = kind == "arena";
    if act == 0 {
        while g.p.clvl < 8 {
            let need = crate::game::xp_to_next(g.p.clvl) - g.p.xp + 1.0;
            g.gain_xp(need);
        }
        g.p.hp = g.p.max_hp;
    }
    let mut low = 1.0f32;
    let k = std::env::var("ASHEN_RIVAL").ok().and_then(|v| v.parse::<u8>().ok()).unwrap_or(0) % 8;
    if arena {
        g.arena_choice(act as u8);
    } else {
        g.ex.rival_next = k;
        g.ex.rival_state = 1;
        g.rival_answer(true);
        let at = g.ex.rival_area.unwrap();
        g.debug_goto(at);
        if let Some((x, y)) = g.mobs.iter().find(|m| m.kind == crate::mobs::Kind::Rival).map(|m| (m.x, m.y)) {
            g.mobs.retain(|m| m.kind == crate::mobs::Kind::Rival || (m.x - x).powi(2) + (m.y - y).powi(2) > 400.0);
            g.debug_place_near(x, y, 7.0);
        }
    }
    if std::env::var("ASHEN_TRIALWATCH").is_ok() {
        let r = g.mobs.iter().find(|m| m.kind == crate::mobs::Kind::Rival);
        println!("  hero clvl={} hp={:.0} level tier={:.1} rival={:?}", g.p.clvl, g.p.max_hp, g.tier, r.map(|m| (m.tier, m.max_hp, m.dmg, m.rank)));
    }
    let what = if arena { format!("arena{}", act + 1) } else { format!("rival{k} {}", crate::extras::RIVALS[k as usize].0) };
    let deaths0 = g.stats.deaths;
    for t in 0..60 * 60 * 8 {
        let inp = bot.act(g, t);
        g.update(&inp);
        g.sfx.clear();
        let secs = t as f32 / 60.0;
        if let Some(m) = g.mobs.iter().find(|m| m.kind == crate::mobs::Kind::Rival && m.alive()) {
            low = low.min(m.hp / m.max_hp);
        }
        if arena {
            if let Some(r) = g.ex.arena.as_ref().filter(|r| r.done) {
                println!("trial {what:<26} {class:<10} WON  {:>6.1}s deaths={}", r.time, g.stats.deaths - deaths0);
                return;
            }
            if g.stats.deaths > deaths0 {
                let wave = g.ex.arena.as_ref().map_or(0, |r| r.wave);
                println!("trial {what:<26} {class:<10} LOST {secs:>6.1}s at wave {wave}");
                return;
            }
        } else {
            if g.ex.rival_state == 0 {
                println!("trial {what:<26} {class:<10} WON  {secs:>6.1}s deaths={}", g.stats.deaths - deaths0);
                return;
            }
            if g.stats.deaths > deaths0 {
                println!("trial {what:<26} {class:<10} LOST {secs:>6.1}s (rival down to {:.0}%)", low * 100.0);
                return;
            }
        }
    }
    let alive: Vec<String> = g.mobs.iter().filter(|m| m.alive()).map(|m| format!("{:?} charm={:.0}", m.kind, m.charm)).collect();
    println!("trial {what:<26} {class:<10} TIMEOUT in {} wave={:?} alive={alive:?} clvl={}", g.level_name, g.ex.arena.as_ref().map(|r| r.wave), g.p.clvl);
}

pub fn run(dir: Option<&str>, tall: bool) -> i32 {
    let h = if tall { SH_TALL } else { SH_WIDE };
    // ASHEN_PLAYERS=8: the bot plays as if eight heroes were in the game (before the first level is built).
    if let Some(n) = std::env::var("ASHEN_PLAYERS").ok().and_then(|n| n.parse::<u8>().ok()) {
        crate::binds::set_players_quiet(n);
    }
    let mut g = Game::new(7, h);
    // ASHEN_CLASS=druid / ASHEN_ACT=4: let the bot play any hero, from any act (crash hunting).
    if let Ok(c) = std::env::var("ASHEN_CLASS") {
        let class = crate::skills::ALL_CLASSES.iter().copied().find(|k| k.key() == c).unwrap_or(crate::skills::Class::Sorceress);
        g.set_class(class);
        // Every skill learned, so the bot uses them all.
        for s in class.tree() {
            g.p.skills.rank[*s as usize] = 3;
        }
    }
    if let Some(act) = std::env::var("ASHEN_ACT").ok().and_then(|a| a.parse::<usize>().ok()).filter(|a| *a > 1) {
        let skills = g.p.skills.clone();
        g.act_start(act - 1);
        let points = g.p.skills.points;
        g.p.skills = skills;
        g.p.skills.points = points;
    }
    // ASHEN_ALLIES=valkyrie,druid: co-op test allies (party.rs) beside the bot, ready for the same act.
    let mut ally_bots = vec![];
    if let Ok(list) = std::env::var("ASHEN_ALLIES") {
        let act = std::env::var("ASHEN_ACT").ok().and_then(|a| a.parse::<usize>().ok()).unwrap_or(1);
        for (n, key) in list.split(',').filter(|k| !k.is_empty()).take(7).enumerate() {
            let class = crate::skills::ALL_CLASSES.iter().copied().find(|k| k.key() == key).unwrap_or(crate::skills::Class::Sorceress);
            let k = g.add_ally(class, &format!("ALLY {}", n + 1));
            g.as_hero(k, |g| {
                if act > 1 {
                    g.act_gear(act - 1);
                }
                for s in class.tree() {
                    g.p.skills.rank[*s as usize] = 3;
                }
            });
            ally_bots.push(Bot { path: vec![], goal: (0.0, 0.0), repath: 0, reach_cache: ((i32::MIN, 0), false, 0), whiff: (0, 0, 0) });
        }
        crate::binds::set_players_quiet(1 + ally_bots.len() as u8);
    }
    // ASHEN_TRIAL=rival|arena (scripts/trials.sh): the bot fights a rival duel or runs the act's arena.
    if let Ok(kind) = std::env::var("ASHEN_TRIAL") {
        trial(&mut g, &kind);
        return 0;
    }
    // ASHEN_BENCH=1 (scripts/balance-bench.sh): a fixed fight instead of a run, so heroes compare fairly.
    if std::env::var("ASHEN_BENCH").is_ok() {
        bench(&mut g);
        return 0;
    }
    let mut scr = Screen::new(h);
    if let Some(d) = dir {
        std::fs::create_dir_all(d).ok();
    }
    let shots = [2u32, 400, 1200, 2400, 3600];
    // ASHEN_MINUTES=40: a longer run (whole acts); ASHEN_GOD=1 keeps the bot alive so it reaches the bosses.
    let minutes = std::env::var("ASHEN_MINUTES").ok().and_then(|m| m.parse::<u32>().ok()).unwrap_or(6);
    let god = std::env::var("ASHEN_GOD").map_or(false, |v| v == "1");
    let total = if dir.is_some() { 3601 } else { 60 * 60 * minutes };
    let t0 = std::time::Instant::now();
    let mut draw_time = std::time::Duration::ZERO;
    let mut draws = 0;
    let mut bot = Bot { path: vec![], goal: (0.0, 0.0), repath: 0, reach_cache: ((i32::MIN, 0), false, 0), whiff: (0, 0, 0) };
    let mut visited = std::collections::HashSet::new();
    let (mut next_action, mut action_shots) = (0u32, 0);
    let mut last_bosses = 0;
    let mut last_deaths = 0;
    let mut last_dialog = None;
    for t in 0..total {
        let inp = bot.act(&g, t);
        for (k, ab) in ally_bots.iter_mut().enumerate() {
            let leader = (g.p.x, g.p.y);
            g.swap_hero(k);
            let ai = ally_act(ab, &g, t, leader);
            g.swap_hero(k);
            g.allies[k].inp = ai;
        }
        g.update(&inp);
        g.sfx.clear();
        // Ylgrath fled: the bot can't cross acts for the Stillpoint, so it's handed over (tests cover the fetch).
        if g.quest.stillpoint == 1 && g.dialog.is_none() {
            g.debug_grant_stillpoint();
        }
        if god && g.p.hp < g.p.max_hp * 0.5 {
            g.p.hp = g.p.max_hp;
        }
        // ASHEN_BOSSWATCH=1: every 5 s while a boss is in the level: its life, its distance, what it's doing.
        if std::env::var("ASHEN_BOSSWATCH").is_ok() && t % 300 == 0 {
            {
                let tgt = g.bot_target().map(|(x, y, d, v)| format!("{x:.0},{y:.0} d={d:.1} vis={v} path={}", g.bot_path(x, y).is_some()));
                println!("  watch t={}s {} at {:.1},{:.1} target={tgt:?} portal={:?} token={:?}", t / 60, g.level_name, g.p.x, g.p.y, g.bot_portal(), g.bot_token());
                let near: Vec<String> = g.mobs.iter().filter(|m| m.alive() && (m.x - g.p.x).powi(2) + (m.y - g.p.y).powi(2) < 9.0).map(|m| format!("{:?}@{:.1},{:.1} charm={:.0} hp={:.0}/{:.0} st={:?} inv={:.1}", m.kind, m.x, m.y, m.charm, m.hp, m.max_hp, m.state, m.invuln)).collect();
                let path = g.bot_portal().map(|(x, y)| g.bot_path(x, y).map(|p| p.len()));
                println!("      mana={:.0}/{:.0} embrace={:.1} dialog={:?} state={:?} pull={:.1} cast_t={:.2} stun? moving={} path_to_portal={path:?} near={near:?} inp={:?}", g.p.mana, g.p.max_mana, g.p.embrace_t, g.dialog.as_ref().map(|d| d.name), g.state, g.pull.2, g.p.cast_t, g.p.moving, (inp.move_x, inp.move_y, inp.cast, inp.cast2, inp.confirm));
            }
            if std::env::var("ASHEN_GRID").is_ok() && t / 60 == 60 {
                let (px, py) = (g.p.x as i32, g.p.y as i32);
                for y in py - 6..=py + 6 {
                    let row: String = (px - 6..=px + 6).map(|x| {
                        let here = |mx: f32, my: f32| mx as i32 == x && my as i32 == y;
                        if here(g.p.x, g.p.y) { '@' }
                        else if let Some(m) = g.mobs.iter().find(|m| m.alive() && here(m.x, m.y)) { if crate::breakables::is_prop(m.kind) { 'p' } else { 'M' } }
                        else if g.d.walkable(x, y) { '.' } else { '#' }
                    }).collect();
                    println!("      grid {row}");
                }
            }
            if let Some(m) = g.mobs.iter().find(|m| m.boss && m.alive()) {
                let d = ((m.x - g.p.x).powi(2) + (m.y - g.p.y).powi(2)).sqrt();
                println!(
                    "  watch t={}s {:?} hp={:.0}/{:.0} dist={d:.1} state={:?} invuln={:.1} rush={:.1} dark={:.1} los={} player_hp={:.0}/{:.0} casts={} hits={}",
                    t / 60, m.kind, m.hp, m.max_hp, m.state, m.invuln, m.rush, g.dark_t, g.d.los(g.p.x, g.p.y, m.x, m.y), g.p.hp, g.p.max_hp, g.stats.casts, g.stats.hits
                );
            }
        }
        // ASHEN_DEATHS=1: what was around the hero each time it died (balance hunting).
        let dead_now = matches!(g.state, crate::game::State::Dead(_));
        if std::env::var("ASHEN_DEATHS").is_ok() && dead_now && last_deaths == 0 {
            last_deaths = 1;
            let mut near: Vec<String> = g
                .mobs
                .iter()
                .filter(|m| m.alive() && m.charm <= 0.0 && (m.x - g.p.x).powi(2) + (m.y - g.p.y).powi(2) < 100.0)
                .map(|m| format!("{:?}{}", m.kind, match (m.superu, m.rank) { (u, _) if u > 0 => "*SUPER", (_, crate::mobs::Rank::Champion) => "*C", (_, crate::mobs::Rank::Elite) => "*E", (_, crate::mobs::Rank::Minion) => "*m", _ => "" }))
                .collect();
            near.sort();
            let shots: Vec<String> = g.shots.iter().map(|s| format!("{:?}", s.kind)).collect();
            println!("  death {} at t={}s in {} at {:.0},{:.0}: near {:?} shots={:?} hazards={} heat={:.2} fell={}", g.stats.deaths, t / 60, g.level_name, g.p.x, g.p.y, near, shots, g.hazards.len(), g.heat(), g.stats.kills_fell);
        }
        if !dead_now {
            last_deaths = 0;
        }
        if dir.is_none() && minutes > 6 && g.stats.bosses != last_bosses {
            last_bosses = g.stats.bosses;
            let tokens = g.bot_token().map(|(x, y)| format!("{x:.1},{y:.1} walkable={} path={}", !g.d.blocked(x, y, 0.3), g.bot_path(x, y).is_some()));
            println!("  [{:>3} min] boss down in {} at {:.1},{:.1} (token: {tokens:?}) quest={}", t / 3600, g.level_name, g.p.x, g.p.y, g.quest_log());
        }
        if visited.insert(g.level) && dir.is_none() && minutes > 6 {
            println!("  [{:>3} min] entered {}  quest={}", t / 3600, g.level_name, g.quest_log());
        }
        let dname = g.dialog.as_ref().map(|d| (d.name, d.page, d.pages.len(), d.options.iter().map(|o| o.0.clone()).collect::<Vec<_>>()));
        if dir.is_none() && std::env::var("ASHEN_TRACE").is_ok() && dname != last_dialog {
            println!("    t={t} dialog {:?}", dname);
            last_dialog = dname;
        }
        if dir.is_none() && std::env::var("ASHEN_TRACE").is_ok() && t % 600 == 0 {
            println!(
                "    t={t} {} at {:.1},{:.1} token={:?} dialog={:?} target={:?} hp={:.0} state={:?}",
                g.level_name,
                g.p.x,
                g.p.y,
                g.bot_token(),
                g.dialog.as_ref().map(|d| d.name),
                g.bot_target().map(|t| (t.0 as i32, t.1 as i32, t.2 as i32, t.3, g.mobs.iter().find(|m| m.alive() && (m.x - t.0).abs() < 0.01 && (m.y - t.1).abs() < 0.01).map(|m| (m.kind, m.name.clone(), m.neutral, m.state)))),
                g.p.hp,
                g.state
            );
            println!("      food={:.0} bag={:?} vial={:.0} pots={}+{}/{} food_on_floor={:?} portal={:?}", g.p.food, g.p.food_bag, g.p.vial, g.p.hp_pots, g.p.mp_pots, g.belt_cap(), g.bot_food(), g.bot_portal());
        }
        if dir.is_none() && minutes > 6 && t > 0 && t % (3600 * 5) == 0 {
            println!("  [{:>3} min] {} at {:.0},{:.0} clvl={} kills={} bosses={} quest={}", t / 3600, g.level_name, g.p.x, g.p.y, g.p.clvl, g.kills, g.stats.bosses, g.quest_log());
        }
        if let Some(d) = dir {
            let action = g.fire_active() && t >= next_action && action_shots < 3;
            if action {
                action_shots += 1;
                next_action = t + 600;
            }
            if shots.contains(&t) || action {
                let t1 = std::time::Instant::now();
                g.draw(&mut scr);
                draw_time += t1.elapsed();
                draws += 1;
                let path = format!("{d}/frame_{t:05}.bmp");
                write_bmp(&path, &scr).expect("write snapshot");
                println!("wrote {path}  {} hp={:.0} foes={} quest={}", g.level_name, g.p.hp, g.alive_mobs(), g.quest.log());
            }
        } else if t % 4 == 0 {
            let t1 = std::time::Instant::now();
            g.draw(&mut scr);
            draw_time += t1.elapsed();
            draws += 1;
        }
        assert!(g.p.x.is_finite() && g.p.y.is_finite(), "player position went non-finite");
        assert!(g.d.walkable(g.p.x.floor() as i32, g.p.y.floor() as i32), "player inside a wall at {:.2},{:.2} in {}", g.p.x, g.p.y, g.level_name);
    }
    for a in &g.allies {
        println!("ally {} {:<10} clvl={} deaths={} casts={} dealt={} hits={} taken={:.0} skills={:?}", a.st.hero_name, a.st.p.skills.class.key(), a.st.p.clvl, a.st.stats.deaths, a.st.stats.casts, a.st.stats.dealt, a.st.stats.hits, a.st.stats.damage_taken, (a.st.p.skills.primary, a.st.p.skills.secondary));
    }
    println!(
        "selftest ok: {} ticks in {:.2?}, avg draw {:.2?}, kills={} clvl={} seals={} quest={:?} acts2-5={}/{}/{}/{} tokens={}/{}/{}/{} levels visited={} stats={:?}",
        total,
        t0.elapsed(),
        draw_time / draws.max(1),
        g.kills,
        g.p.clvl,
        g.quest.seal_count(),
        g.quest.stage,
        g.quest.stage2,
        g.quest.stage3,
        g.quest.stage4,
        g.quest.stage5,
        g.quest.rune_count(),
        g.quest.sigil_count(),
        g.quest.key_count(),
        g.quest.pearl_count(),
        visited.len(),
        g.stats
    );
    if let Some(d) = dir {
        staged(d, h, &mut scr);
    }
    0
}

/// One frame per area and feature, for eyeballing art and layout.
fn staged(d: &str, h: i32, scr: &mut Screen) {
    let save = |g: &mut Game, scr: &mut Screen, name: &str| {
        g.draw(scr);
        write_bmp(&format!("{d}/{name}.bmp"), scr).expect("write snapshot");
        println!("staged {name}: {}", g.level_name);
    };
    let idle = |g: &mut Game, n: u32| {
        for _ in 0..n {
            g.update(&Input::default());
            g.sfx.clear();
        }
    };
    // Town, with the title banner, then a conversation.
    let mut g = Game::new(7, h);
    idle(&mut g, 30);
    save(&mut g, scr, "town");
    idle(&mut g, 400);
    g.debug_talk(Role::Elder);
    save(&mut g, scr, "dialog");
    g.dialog = None;
    g.debug_talk(Role::Merchant);
    save(&mut g, scr, "shop");
    g.dialog = None;
    // The wilds next to a pack.
    if let Some((x, y)) = g.bot_target().map(|t| (t.0, t.1)) {
        g.p.x = x + 4.0;
        g.p.y = y + 4.0;
        if g.d.blocked(g.p.x, g.p.y, 0.3) {
            g.p.x = x;
            g.p.y = y + 2.0;
        }
        idle(&mut g, 40);
        save(&mut g, scr, "wilds");
    }
    // Each dungeon's first floor, and its boss.
    for k in 0..DUNGEONS.len() {
        g.debug_goto(LevelId::Dungeon(k, 0));
        idle(&mut g, 20);
        save(&mut g, scr, &format!("dungeon{k}"));
        g.debug_goto(LevelId::Dungeon(k, DUNGEONS[k].floors - 1));
        g.p.max_hp = 9999.0;
        g.p.hp = 9999.0;
        if g.debug_near_boss() {
            for t in 0..150 {
                g.update(&Input { cast: t % 30 < 10, ..Input::default() });
                g.sfx.clear();
            }
            save(&mut g, scr, &format!("boss{k}"));
        }
    }
    // The ending (Ylgrath only dies for good to one carrying the Stillpoint).
    g.quest.stage7 = 2;
    g.quest.stillpoint = 2;
    g.debug_kill_boss();
    idle(&mut g, 60 * 6);
    save(&mut g, scr, "victory");
    // Skills: the tree, Inferno into a pack, Fire Nova.
    {
        use crate::skills::Skill;
        let mut g = Game::new(7, h);
        g.debug_goto(LevelId::Dungeon(0, 0));
        idle(&mut g, 200);
        g.p.clvl = 6;
        g.p.skills.points = 3;
        g.update(&Input { skills: true, ..Input::default() });
        g.tree.as_mut().unwrap().sel = Skill::Inferno as usize;
        save(&mut g, scr, "skills_tree");
        g.tree = None;
        g.p.skills.rank[Skill::Inferno as usize] = 3;
        g.p.skills.rank[Skill::FireNova as usize] = 2;
        g.p.skills.primary = Skill::Inferno;
        g.p.skills.secondary = Skill::FireNova;
        g.p.mana = 50.0;
        if let Some((x, y)) = g.bot_target().map(|t| (t.0, t.1)) {
            let (px, py) = (g.p.x, g.p.y);
            let _ = (px, py);
            g.debug_place_near(x, y, 2.2);
        }
        for _ in 0..30 {
            let (sx, sy) = g.bot_target().map(|t| crate::iso::to_screen(t.0 - g.p.x, t.1 - g.p.y)).unwrap_or((1.0, 0.0));
            let l = (sx * sx + sy * sy).sqrt().max(0.01);
            g.update(&Input { cast: true, aim_x: sx / l, aim_y: sy / l, ..Input::default() });
            g.sfx.clear();
        }
        save(&mut g, scr, "skills_inferno");
        g.p.mana = 50.0;
        g.update(&Input { cast2: true, ..Input::default() });
        idle(&mut g, 10);
        save(&mut g, scr, "skills_nova");
        // Step 2: Fire Wall across the nearest pack, then Combust; Blaze trail while running.
        g.p.clvl = 12;
        g.p.skills.rank[Skill::FireWall as usize] = 3;
        g.p.skills.rank[Skill::Warmth as usize] = 1;
        g.p.skills.rank[Skill::Blaze as usize] = 2;
        g.p.skills.rank[Skill::Combust as usize] = 2;
        g.p.mana = 80.0;
        g.p.max_mana = 80.0;
        if let Some((x, y)) = g.bot_target().map(|t| (t.0, t.1)) {
            g.debug_place_near(x, y, 3.5);
            g.p.cast_cd = 0.0;
            g.cast_skill(Skill::FireWall, x, y);
        }
        idle(&mut g, 45);
        save(&mut g, scr, "skills_firewall");
        g.p.cast_cd = 0.0;
        g.cast_skill(Skill::Combust, g.p.x, g.p.y);
        idle(&mut g, 6);
        save(&mut g, scr, "skills_combust");
        g.p.cast_cd = 0.0;
        g.cast_skill(Skill::Blaze, g.p.x, g.p.y);
        for t in 0..50 {
            g.update(&Input { move_x: if t < 25 { 1.0 } else { 0.3 }, move_y: if t < 25 { 0.2 } else { 1.0 }, ..Input::default() });
            g.sfx.clear();
        }
        save(&mut g, scr, "skills_blaze");
        g.p.skills.points = 2;
        g.update(&Input { skills: true, ..Input::default() });
        g.tree.as_mut().unwrap().sel = Skill::Combust as usize;
        save(&mut g, scr, "skills_tree2");
        g.tree = None;
        // Step 3: a meteor on its way down, a hydra, Ash Phoenix wings, and the full tree.
        g.p.clvl = 18;
        for sk in [Skill::Meteor, Skill::Mastery, Skill::Hydra, Skill::Phoenix] {
            g.p.skills.rank[sk as usize] = 2;
        }
        g.p.mana = 200.0;
        g.p.max_mana = 200.0;
        let target = g.bot_target().map(|t| (t.0, t.1)).unwrap_or((g.p.x + 3.0, g.p.y));
        g.debug_place_near(target.0, target.1, 4.0);
        g.p.cast_cd = 0.0;
        g.cast_skill(Skill::Meteor, target.0, target.1);
        idle(&mut g, 35);
        save(&mut g, scr, "skills_meteor");
        idle(&mut g, 30);
        g.p.cast_cd = 0.0;
        g.cast_skill(Skill::Hydra, target.0, target.1);
        idle(&mut g, 70);
        save(&mut g, scr, "skills_hydra");
        g.p.cast_cd = 0.0;
        g.cast_skill(Skill::Phoenix, g.p.x, g.p.y);
        for _ in 0..20 {
            g.update(&Input { move_x: 0.6, move_y: 0.4, ..Input::default() });
            g.sfx.clear();
        }
        save(&mut g, scr, "skills_phoenix");
        g.p.skills.points = 1;
        g.update(&Input { skills: true, ..Input::default() });
        g.tree.as_mut().unwrap().sel = Skill::Phoenix as usize;
        save(&mut g, scr, "skills_tree3");
        g.tree = None;
    }
    // The front end: title, character select (with a delete prompt), class select, naming, options.
    {
        use crate::menu::{Menu, Stage};
        use crate::save::HeroInfo;
        use crate::skills::Class;
        let g = Game::new(7, h);
        let heroes = vec![
            HeroInfo { slot: "morwen".into(), name: "MORWEN".into(), class: Class::Sorceress, clvl: 21, act: 1, difficulty: 0, hardcore: false, fallen: false },
            HeroInfo { slot: "carmilla".into(), name: "CARMILLA".into(), class: Class::Vampire, clvl: 9, act: 0, difficulty: 0, hardcore: false, fallen: false },
            HeroInfo { slot: "isolde".into(), name: "ISOLDE".into(), class: Class::Sorceress, clvl: 34, act: 1, difficulty: 1, hardcore: false, fallen: false },
        ];
        let mut m = Menu::new(heroes);
        let shot = |m: &mut Menu, scr: &mut Screen, name: &str| {
            for _ in 0..90 {
                m.update(&Input::default());
            }
            m.draw(scr, &g.art);
            write_bmp(&format!("{d}/{name}.bmp"), scr).expect("write snapshot");
            println!("staged {name}");
        };
        shot(&mut m, scr, "menu_title");
        // The PortMaster cover (port/cover.png): the title screen with the handheld's controls along the bottom.
        {
            let (w, hh) = (scr.w, scr.px.len() as i32 / scr.w);
            scr.blend(0, hh - 64, w, 64, crate::gfx::BLACK, 0.95);
            scr.fill(0, hh - 64, w, 1, crate::gfx::rgb(0x8a6a38));
            let col = crate::gfx::rgb(0xd8c090);
            scr.text("STICK / D-PAD: MOVE   A / X: SKILLS   L3: RUN   B: BACK   HOLD SELECT: EAT", w / 2, hh - 54, col, crate::gfx::Align::Center, 1);
            scr.text("L1 / Y: POTIONS   R1: CYCLE SKILL   L2: SKILL TREE   START: BAG   SELECT: MAP", w / 2, hh - 40, col, crate::gfx::Align::Center, 1);
            scr.text("PRESS START", w / 2, hh - 22, crate::gfx::rgb(0xff8040), crate::gfx::Align::Center, 1);
            write_bmp(&format!("{d}/port_cover.bmp"), scr).expect("write snapshot");
            println!("staged port_cover");
        }
        // The quit box (B / Esc on the title).
        m.update(&Input { cancel: true, ..Input::default() });
        shot(&mut m, scr, "menu_quit");
        m.update(&Input { cancel: true, ..Input::default() });
        m.stage = Stage::Heroes;
        m.sel = 1;
        shot(&mut m, scr, "menu_heroes");
        {
            // A full roster: the list scrolls and the buttons stay on screen.
            let classes = crate::skills::ALL_CLASSES;
            let many: Vec<HeroInfo> = (0..10)
                .map(|k| HeroInfo { slot: format!("h{k}"), name: format!("HERO {}", k + 1), class: classes[k % classes.len()], clvl: 5 + k as u32 * 3, act: k % 4, difficulty: 0, hardcore: k == 2, fallen: k == 1 })
                .collect();
            let mut mm = Menu::new(many);
            mm.stage = Stage::Heroes;
            mm.sel = 9;
            shot(&mut mm, scr, "menu_heroes_many");
        }
        m.stage = Stage::Delete(0);
        m.sel = 1;
        shot(&mut m, scr, "menu_delete");
        m.stage = Stage::Create;
        m.sel = 1;
        shot(&mut m, scr, "menu_create");
        m.stage = Stage::Name;
        m.class_sel = 1;
        m.name = "CARMILLA".into();
        m.sel = 3;
        m.hardcore = true;
        shot(&mut m, scr, "menu_name");
        m.stage = Stage::Options;
        m.sel = 0;
        shot(&mut m, scr, "menu_options");
        // Online (online.rs): host or join, the address and password, a new host's key.
        m.stage = Stage::Title;
        m.sel = 1;
        shot(&mut m, scr, "menu_title_online");
        m.stage = Stage::Online;
        m.sel = 1;
        shot(&mut m, scr, "menu_online");
        m.stage = Stage::NetSetup;
        m.sel = 0;
        m.debug_net(false, "192.168.1.20", "secret", None);
        shot(&mut m, scr, "menu_online_join");
        m.debug_net(true, "4747", "", Some("4C39 C0D1 4EB9 C22B C898 9677".into()));
        m.sel = 1;
        shot(&mut m, scr, "menu_online_host");
        m.ask_trust("192.168.1.20".into(), [0x4c; 32]);
        shot(&mut m, scr, "menu_online_trust");
        // The login server's screens (lobby_ui.rs).
        for (k, which) in ["address", "login", "heroes", "games"].iter().enumerate() {
            let mut l = crate::lobby_ui::LobbyUi::new("192.168.1.50".into());
            if k > 0 {
                l.debug_screen(which);
            }
            l.draw(scr, &g.art);
            write_bmp(&format!("{d}/server_{which}.bmp"), scr).expect("write snapshot");
        }
    }
    // The painted act cards (loading into an act), the card fading into the town, and every act's ending.
    {
        let g = Game::new(7, h);
        for act in 0..7 {
            let line = format!("{}  -  LOADING...", Game::waypoint_name(crate::world::LevelId::land(act)));
            if !crate::render::draw_act_card(scr, &g.art, act, &line, 1.0) {
                crate::render::draw_loading(scr, &line);
            }
            write_bmp(&format!("{d}/act_card_{}.bmp", act + 1), scr).expect("write snapshot");
        }
        let mut g = Game::new(7, h);
        g.banner_t = 0.0;
        g.show_act_card();
        g.act_card = Some((0, crate::game::ACT_CARD_FADE * 0.5));
        save(&mut g, scr, "act_card_fading");
        for act in 0..7 {
            let mut g = Game::new(7, h);
            g.banner_t = 0.0;
            let q = &mut g.quest;
            for (k, s) in [&mut q.stage2, &mut q.stage3, &mut q.stage4, &mut q.stage5, &mut q.stage6, &mut q.stage7].into_iter().enumerate() {
                if k < act {
                    *s = 3;
                }
            }
            assert_eq!(g.ending_act(), act);
            g.state = State::Victory(6.0);
            save(&mut g, scr, &format!("ending_{}", act + 1));
        }
    }
    // The class select screen, then the vampire at work in the crypt.
    {
        use crate::skills::{Class, Skill};
        let mut g = Game::new(7, h);
        g.choose = Some(1);
        save(&mut g, scr, "choose_class");
        g.choose = None;
        g.set_class(Class::Vampire);
        g.p.clvl = 18;
        for s in crate::skills::VAMPIRE {
            g.p.skills.rank[s as usize] = 3;
        }
        g.p.base_mana = 400.0;
        g.p.base_hp = 9000.0;
        g.p.recalc();
        g.p.mana = 400.0;
        g.p.hp = 9000.0;
        g.p.skills.primary = Skill::BloodLance;
        g.p.skills.secondary = Skill::BatSwarm;
        g.debug_goto(LevelId::Dungeon(1, 0));
        g.banner_t = 0.0;
        idle(&mut g, 100);
        let target = g.bot_target().map(|t| (t.0, t.1)).unwrap_or((g.p.x + 3.0, g.p.y));
        g.debug_place_near(target.0, target.1, 3.0);
        idle(&mut g, 10);
        save(&mut g, scr, "vampire_idle");
        g.p.cast_cd = 0.0;
        g.cast_skill(Skill::BatSwarm, target.0, target.1);
        for _ in 0..6 {
            g.p.cast_cd = 0.0;
            g.cast_skill(Skill::BloodLance, target.0, target.1);
            idle(&mut g, 4);
        }
        save(&mut g, scr, "vampire_bats");
        g.p.cast_cd = 0.0;
        g.cast_skill(Skill::Mesmerize, target.0, target.1);
        g.p.cast_cd = 0.0;
        g.p.skills.cooldown = [0.0; crate::skills::ALL.len()];
        g.cast_skill(Skill::BloodMoon, target.0, target.1);
        idle(&mut g, 40);
        save(&mut g, scr, "vampire_moon");
        g.p.cast_cd = 0.0;
        g.cast_skill(Skill::Embrace, g.p.x, g.p.y);
        idle(&mut g, 20);
        g.p.cast_cd = 0.0;
        g.cast_skill(Skill::CrimsonNova, g.p.x, g.p.y);
        idle(&mut g, 8);
        save(&mut g, scr, "vampire_embrace");
        g.p.skills.points = 2;
        g.update(&Input { skills: true, ..Input::default() });
        save(&mut g, scr, "vampire_tree");
        g.tree = None;
    }
    // The inventor: gadgets everywhere.
    {
        use crate::skills::{Class, Skill};
        let mut g = Game::new(7, h);
        g.set_class(Class::Inventor);
        g.p.clvl = 18;
        for s in crate::skills::INVENTOR {
            g.p.skills.rank[s as usize] = 3;
        }
        g.p.base_hp = 9000.0;
        g.p.recalc();
        g.p.hp = 9000.0;
        g.p.skills.primary = Skill::RayPistol;
        g.p.skills.secondary = Skill::ClockBomb;
        g.debug_goto(LevelId::Dungeon(0, 0));
        g.banner_t = 0.0;
        idle(&mut g, 100);
        let target = g.bot_target().map(|t| (t.0, t.1)).unwrap_or((g.p.x + 3.0, g.p.y));
        g.debug_place_near(target.0, target.1, 4.0);
        let cast = |g: &mut Game, s: Skill, x: f32, y: f32| {
            g.p.mana = g.p.max_mana * 0.5;
            g.p.overheat = 0.0;
            g.p.cast_cd = 0.0;
            g.p.skills.cooldown = [0.0; crate::skills::ALL.len()];
            g.cast_skill(s, x, y);
        };
        cast(&mut g, Skill::Turret, target.0, target.1);
        cast(&mut g, Skill::Spider, target.0, target.1);
        idle(&mut g, 30);
        cast(&mut g, Skill::ClockBomb, target.0, target.1);
        idle(&mut g, 30);
        cast(&mut g, Skill::ArcCoil, target.0, target.1);
        cast(&mut g, Skill::RayPistol, target.0, target.1);
        idle(&mut g, 3);
        g.p.mana = g.p.max_mana * 0.2;
        save(&mut g, scr, "inventor_gadgets");
        // Her rapier, mid-lunge.
        g.p.skills.rank[Skill::Rapier as usize] = 3;
        g.p.cast_cd = 0.0;
        g.cast_skill(Skill::Rapier, target.0, target.1);
        idle(&mut g, 8);
        save(&mut g, scr, "inventor_rapier");
        cast(&mut g, Skill::AirshipStrike, target.0, target.1);
        cast(&mut g, Skill::TeslaField, target.0, target.1);
        idle(&mut g, 25);
        save(&mut g, scr, "inventor_airship");
        let (px, py) = (g.p.x, g.p.y);
        cast(&mut g, Skill::SteamSuit, px, py);
        idle(&mut g, 10);
        save(&mut g, scr, "inventor_suit");
        g.p.skills.points = 2;
        g.update(&Input { skills: true, ..Input::default() });
        save(&mut g, scr, "inventor_tree");
        g.tree = None;
    }
    // The Valkyrie: spear and frost, a frozen foe, her wings, the warhorse, the blizzard.
    {
        use crate::skills::{Class, Skill};
        let mut g = Game::new(7, h);
        g.set_class(Class::Valkyrie);
        g.p.clvl = 18;
        for s in crate::skills::VALKYRIE {
            g.p.skills.rank[s as usize] = 3;
        }
        g.p.base_hp = 9000.0;
        g.p.recalc();
        g.p.hp = 9000.0;
        g.p.skills.primary = Skill::RuneSpear;
        g.p.skills.secondary = Skill::RimeSweep;
        g.debug_goto(LevelId::Dungeon(0, 0));
        g.banner_t = 0.0;
        idle(&mut g, 100);
        let target = g.bot_target().map(|t| (t.0, t.1)).unwrap_or((g.p.x + 3.0, g.p.y));
        g.debug_place_near(target.0, target.1, 2.0);
        let cast = |g: &mut Game, s: Skill, x: f32, y: f32| {
            g.p.mana = g.p.max_mana * 0.6;
            g.p.cast_cd = 0.0;
            g.p.skills.cooldown = [0.0; crate::skills::ALL.len()];
            g.cast_skill(s, x, y);
        };
        cast(&mut g, Skill::RimeSweep, target.0, target.1);
        idle(&mut g, 4);
        save(&mut g, scr, "valkyrie_sweep");
        // Freeze whoever is nearest.
        if let Some(i) = g.mobs.iter().position(|m| m.alive() && (m.x - g.p.x).powi(2) + (m.y - g.p.y).powi(2) < 25.0) {
            g.add_frost(i, 1.0);
        }
        cast(&mut g, Skill::RavenStrike, target.0, target.1);
        idle(&mut g, 12);
        save(&mut g, scr, "valkyrie_frozen");
        cast(&mut g, Skill::GlacierLeap, target.0 + 1.0, target.1 + 1.0);
        idle(&mut g, 4);
        save(&mut g, scr, "valkyrie_leap");
        let (px, py) = (g.p.x, g.p.y);
        cast(&mut g, Skill::Einherjar, px, py);
        cast(&mut g, Skill::Fimbulwinter, px, py);
        idle(&mut g, 40);
        save(&mut g, scr, "valkyrie_fimbulwinter");
        g.p.fimbul_t = 0.0;
        g.p.wings_t = 0.0;
        cast(&mut g, Skill::ValkyrieRide, target.0, target.1);
        idle(&mut g, 8);
        save(&mut g, scr, "valkyrie_ride");
        idle(&mut g, 60);
        g.p.mana = g.p.max_mana;
        idle(&mut g, 2);
        save(&mut g, scr, "valkyrie_valor");
        g.p.skills.points = 2;
        g.update(&Input { skills: true, ..Input::default() });
        save(&mut g, scr, "valkyrie_tree");
        g.tree = None;
    }
    // The Berserker: cleave and blood, her wolf, whirlwind, the red mist.
    {
        use crate::skills::{Class, Skill};
        let mut g = Game::new(7, h);
        g.set_class(Class::Berserker);
        g.p.clvl = 18;
        for s in crate::skills::BERSERKER {
            g.p.skills.rank[s as usize] = 3;
        }
        g.p.base_hp = 9000.0;
        g.p.recalc();
        g.p.hp = 9000.0;
        g.p.skills.primary = Skill::Cleave;
        g.p.skills.secondary = Skill::Whirlwind;
        g.debug_goto(LevelId::Dungeon(0, 0));
        g.banner_t = 0.0;
        idle(&mut g, 100);
        let target = g.bot_target().map(|t| (t.0, t.1)).unwrap_or((g.p.x + 3.0, g.p.y));
        g.debug_place_near(target.0, target.1, 1.6);
        idle(&mut g, 10);
        let cast = |g: &mut Game, s: Skill, x: f32, y: f32| {
            g.p.mana = g.p.max_mana * 0.6;
            g.p.cast_cd = 0.0;
            g.p.skills.cooldown = [0.0; crate::skills::ALL.len()];
            g.cast_skill(s, x, y);
        };
        cast(&mut g, Skill::Rend, target.0, target.1);
        idle(&mut g, 6);
        save(&mut g, scr, "berserker_rend");
        cast(&mut g, Skill::Whirlwind, target.0, target.1);
        idle(&mut g, 30);
        save(&mut g, scr, "berserker_whirlwind");
        idle(&mut g, 120);
        let (px, py) = (g.p.x, g.p.y);
        cast(&mut g, Skill::WarCry, px, py);
        cast(&mut g, Skill::Berserk, px, py);
        idle(&mut g, 8);
        save(&mut g, scr, "berserker_berserk");
        cast(&mut g, Skill::HurlAxe, target.0, target.1);
        idle(&mut g, 10);
        save(&mut g, scr, "berserker_axe");
        g.p.skills.points = 2;
        g.update(&Input { skills: true, ..Input::default() });
        save(&mut g, scr, "berserker_tree");
        g.tree = None;
    }
    // The Inquisitor: the censer on its chain, brands, the lash, binding chains, the sweep, Final Judgment.
    {
        use crate::skills::{Class, Skill};
        let mut g = Game::new(7, h);
        g.set_class(Class::Inquisitor);
        g.p.clvl = 18;
        for s in crate::skills::INQUISITOR {
            g.p.skills.rank[s as usize] = 3;
        }
        g.p.base_hp = 9000.0;
        g.p.recalc();
        g.p.hp = 9000.0;
        g.p.skills.primary = Skill::CenserStrike;
        g.p.skills.secondary = Skill::BrandOfJudgment;
        g.debug_goto(LevelId::Dungeon(0, 0));
        g.banner_t = 0.0;
        idle(&mut g, 100);
        let target = g.bot_target().map(|t| (t.0, t.1)).unwrap_or((g.p.x + 3.0, g.p.y));
        g.debug_place_near(target.0, target.1, 2.4);
        idle(&mut g, 10);
        let cast = |g: &mut Game, s: Skill, x: f32, y: f32| {
            g.p.mana = g.p.max_mana * 0.8;
            g.p.cast_cd = 0.0;
            g.p.skills.cooldown = [0.0; crate::skills::ALL.len()];
            g.cast_skill(s, x, y);
        };
        let target = g.bot_target().map(|t| (t.0, t.1)).unwrap_or(target);
        cast(&mut g, Skill::BrandOfJudgment, target.0, target.1);
        idle(&mut g, 4);
        // The whip (docs/INQUISITOR_WHIP_PLAN.md): wind-up, the lash unrolling, the crack; then the combo's overhead crack.
        cast(&mut g, Skill::CenserStrike, target.0, target.1);
        idle(&mut g, 4);
        save(&mut g, scr, "inquisitor_whip_windup");
        idle(&mut g, 6);
        save(&mut g, scr, "inquisitor_strike");
        idle(&mut g, 6);
        save(&mut g, scr, "inquisitor_strike_crack");
        idle(&mut g, 16);
        let target = g.bot_target().map(|t| (t.0, t.1)).unwrap_or(target);
        cast(&mut g, Skill::CenserStrike, target.0, target.1);
        idle(&mut g, 32);
        let target = g.bot_target().map(|t| (t.0, t.1)).unwrap_or(target);
        cast(&mut g, Skill::CenserStrike, target.0, target.1);
        idle(&mut g, 12);
        save(&mut g, scr, "inquisitor_whip_overhead");
        idle(&mut g, 5);
        save(&mut g, scr, "inquisitor_whip_overhead_crack");
        let target = g.bot_target().map(|t| (t.0, t.1)).unwrap_or(target);
        cast(&mut g, Skill::ChainLash, target.0, target.1);
        idle(&mut g, 4);
        save(&mut g, scr, "inquisitor_lash");
        let target = g.bot_target().map(|t| (t.0, t.1)).unwrap_or(target);
        cast(&mut g, Skill::BindingChains, target.0, target.1);
        idle(&mut g, 10);
        save(&mut g, scr, "inquisitor_bind");
        let (px, py) = (g.p.x, g.p.y);
        cast(&mut g, Skill::CenserSweep, px, py);
        idle(&mut g, 20);
        save(&mut g, scr, "inquisitor_sweep");
        idle(&mut g, 120);
        let (px, py) = (g.p.x, g.p.y);
        cast(&mut g, Skill::Purification, px, py);
        cast(&mut g, Skill::FinalJudgment, px, py);
        idle(&mut g, 8);
        save(&mut g, scr, "inquisitor_judgment");
        // Walking toward the camera (the user saw her legs float here).
        g.p.judge_t = 0.0;
        for _ in 0..14 {
            g.update(&Input { move_y: 1.0, ..Input::default() });
            g.sfx.clear();
        }
        save(&mut g, scr, "inquisitor_walk");
        g.p.skills.points = 2;
        g.update(&Input { skills: true, ..Input::default() });
        save(&mut g, scr, "inquisitor_tree");
        g.tree = None;
    }
    // The Storm Warden: arrows, a volley, storm arrows chaining, a trap, her hawk, the rain, the Tempest.
    {
        use crate::skills::{Class, Skill};
        let mut g = Game::new(7, h);
        g.set_class(Class::Warden);
        g.p.clvl = 18;
        for s in crate::skills::WARDEN {
            g.p.skills.rank[s as usize] = 3;
        }
        g.p.base_hp = 9000.0;
        g.p.recalc();
        g.p.hp = 9000.0;
        g.p.skills.primary = Skill::LongbowShot;
        g.p.skills.secondary = Skill::StormArrow;
        g.debug_goto(LevelId::Dungeon(0, 0));
        g.banner_t = 0.0;
        idle(&mut g, 100);
        let target = g.bot_target().map(|t| (t.0, t.1)).unwrap_or((g.p.x + 3.0, g.p.y));
        g.debug_place_near(target.0, target.1, 5.0);
        idle(&mut g, 40);
        let cast = |g: &mut Game, s: Skill, x: f32, y: f32| {
            g.p.mana = g.p.max_mana;
            g.p.cast_cd = 0.0;
            g.p.skills.cooldown = [0.0; crate::skills::ALL.len()];
            g.cast_skill(s, x, y);
        };
        let tgt = |g: &Game, d: (f32, f32)| g.bot_target().map(|t| (t.0, t.1)).unwrap_or(d);
        let t = tgt(&g, target);
        cast(&mut g, Skill::StormHawk, t.0, t.1);
        idle(&mut g, 2);
        cast(&mut g, Skill::LongbowShot, t.0, t.1);
        idle(&mut g, 5);
        save(&mut g, scr, "warden_shot");
        let t = tgt(&g, t);
        cast(&mut g, Skill::Volley, t.0, t.1);
        idle(&mut g, 4);
        save(&mut g, scr, "warden_volley");
        idle(&mut g, 10);
        let t = tgt(&g, t);
        cast(&mut g, Skill::StormArrow, t.0, t.1);
        for _ in 0..16 {
            idle(&mut g, 1);
            if !g.qv.zaps.is_empty() {
                break;
            }
        }
        save(&mut g, scr, "warden_storm_arrow");
        let t = tgt(&g, t);
        cast(&mut g, Skill::ThunderTrap, t.0, t.1);
        idle(&mut g, 3);
        save(&mut g, scr, "warden_trap");
        idle(&mut g, 30);
        // Rain needs open sky in sight: fall back to a spot beside her if the foe is behind a wall.
        let mut t = tgt(&g, t);
        if !g.d.los(g.p.x, g.p.y, t.0, t.1) {
            t = [(2.0, 0.0), (-2.0, 0.0), (0.0, 2.0), (0.0, -2.0)]
                .iter()
                .map(|o| (g.p.x + o.0, g.p.y + o.1))
                .find(|o| g.d.los(g.p.x, g.p.y, o.0, o.1))
                .unwrap_or((g.p.x, g.p.y));
        }
        cast(&mut g, Skill::ArrowRain, t.0, t.1);
        idle(&mut g, 20);
        save(&mut g, scr, "warden_rain");
        let (px, py) = (g.p.x, g.p.y);
        cast(&mut g, Skill::Tempest, px, py);
        for _ in 0..40 {
            idle(&mut g, 1);
            if g.qv.zaps.iter().any(|z| z.sky) {
                break;
            }
        }
        save(&mut g, scr, "warden_tempest");
        g.p.tempest_t = 0.0;
        // Walking toward the camera.
        for _ in 0..14 {
            g.update(&Input { move_y: 1.0, ..Input::default() });
            g.sfx.clear();
        }
        save(&mut g, scr, "warden_walk");
        g.p.skills.points = 2;
        g.message = None;
        g.update(&Input { skills: true, ..Input::default() });
        save(&mut g, scr, "warden_tree");
        g.tree = None;
    }
    // The Reaper: the scythe and its runes, souls, chains, the hourglass, the open Ledger.
    {
        use crate::skills::{Class, Skill};
        let mut g = Game::new(7, h);
        g.set_class(Class::Reaper);
        g.p.clvl = 18;
        for s in crate::skills::REAPER {
            g.p.skills.rank[s as usize] = 3;
        }
        g.p.base_hp = 9000.0;
        g.p.recalc();
        g.p.hp = 9000.0;
        g.p.skills.primary = Skill::ReapingScythe;
        g.p.skills.secondary = Skill::ChainsOfArchive;
        g.debug_goto(LevelId::Dungeon(0, 0));
        g.banner_t = 0.0;
        idle(&mut g, 100);
        let target = g.bot_target().map(|t| (t.0, t.1)).unwrap_or((g.p.x + 3.0, g.p.y));
        g.debug_place_near(target.0, target.1, 2.0);
        idle(&mut g, 6);
        let cast = |g: &mut Game, s: Skill, x: f32, y: f32| {
            g.p.mana = g.soul_cap() * 0.7;
            g.p.cast_cd = 0.0;
            g.p.skills.cooldown = [0.0; crate::skills::ALL.len()];
            g.cast_skill(s, x, y);
        };
        save(&mut g, scr, "reaper_idle");
        for _ in 0..4 {
            cast(&mut g, Skill::ReapingScythe, target.0, target.1);
            idle(&mut g, 2);
        }
        save(&mut g, scr, "reaper_swing");
        cast(&mut g, Skill::ChainsOfArchive, target.0, target.1);
        cast(&mut g, Skill::Hourglass, target.0, target.1);
        cast(&mut g, Skill::SpiritLantern, target.0, target.1);
        idle(&mut g, 8);
        save(&mut g, scr, "reaper_chains");
        let (px, py) = (g.p.x, g.p.y);
        cast(&mut g, Skill::OpenLedger, px, py);
        cast(&mut g, Skill::ScholarSpirits, px, py);
        cast(&mut g, Skill::SoulHarvest, px, py);
        idle(&mut g, 10);
        save(&mut g, scr, "reaper_ledger");
        g.p.skills.points = 2;
        g.update(&Input { skills: true, ..Input::default() });
        save(&mut g, scr, "reaper_tree");
        g.tree = None;
    }
    // The Druid: spores and thorns, her creatures, the balance bar.
    {
        use crate::skills::{Class, Skill};
        let mut g = Game::new(7, h);
        g.set_class(Class::Druid);
        g.p.clvl = 18;
        g.p.base_mana = 150.0;
        for s in crate::skills::DRUID {
            g.p.skills.rank[s as usize] = 3;
        }
        g.p.base_hp = 9000.0;
        g.p.recalc();
        g.p.hp = 9000.0;
        g.p.skills.primary = Skill::SporeCloud;
        g.p.skills.secondary = Skill::RatSwarm;
        g.debug_goto(LevelId::Dungeon(0, 0));
        g.banner_t = 0.0;
        idle(&mut g, 100);
        let target = g.bot_target().map(|t| (t.0, t.1)).unwrap_or((g.p.x + 3.0, g.p.y));
        g.debug_place_near(target.0, target.1, 3.0);
        idle(&mut g, 4);
        let cast = |g: &mut Game, s: Skill, x: f32, y: f32| {
            g.p.mana = g.p.max_mana;
            g.p.cast_cd = 0.0;
            g.p.skills.cooldown = [0.0; crate::skills::ALL.len()];
            g.cast_skill(s, x, y);
        };
        let (px, py) = (g.p.x, g.p.y);
        cast(&mut g, Skill::MossWolf, px, py);
        cast(&mut g, Skill::RatSwarm, px, py);
        cast(&mut g, Skill::SporeCloud, target.0, target.1);
        cast(&mut g, Skill::ThornLash, target.0, target.1);
        cast(&mut g, Skill::FungalBloom, target.0 + 1.0, target.1);
        idle(&mut g, 30);
        save(&mut g, scr, "druid_plague");
        cast(&mut g, Skill::ThornWarden, px, py);
        cast(&mut g, Skill::Pestilence, px, py);
        idle(&mut g, 20);
        save(&mut g, scr, "druid_warden");
        g.p.skills.points = 2;
        g.update(&Input { skills: true, ..Input::default() });
        save(&mut g, scr, "druid_tree");
        g.tree = None;
    }
    // Act 2: Kaldholm, the Frostmarch, each ice dungeon and its herald.
    {
        let mut g = Game::new(7, h);
        g.quest.stage = 3;
        g.debug_goto(LevelId::Frostmarch);
        (g.p.x, g.p.y) = g.start;
        g.banner_t = 0.0;
        idle(&mut g, 60);
        save(&mut g, scr, "act2_town");
        g.debug_talk(Role::Captain);
        save(&mut g, scr, "act2_dialog");
        g.dialog = None;
        if let Some((x, y)) = g.bot_target().map(|t| (t.0, t.1)) {
            g.debug_place_near(x, y, 4.0);
            idle(&mut g, 40);
            save(&mut g, scr, "act2_wilds");
        }
        for k in 4..8 {
            g.debug_goto(LevelId::Dungeon(k, 0));
            g.banner_t = 0.0;
            idle(&mut g, 20);
            save(&mut g, scr, &format!("dungeon{k}"));
            g.debug_goto(LevelId::Dungeon(k, DUNGEONS[k].floors - 1));
            g.p.base_hp = 9999.0;
            g.p.recalc();
            g.p.hp = 9999.0;
            if g.debug_near_boss() {
                for t in 0..170 {
                    g.update(&Input { cast: t % 30 < 10, ..Input::default() });
                    g.sfx.clear();
                }
                save(&mut g, scr, &format!("boss{k}"));
            }
        }
    }
    // Act 3: Mournhold, the Mistwood, and Count Vardak's mist and bat forms.
    {
        let mut g = Game::new(7, h);
        g.quest.stage = 3;
        g.quest.stage2 = 3;
        g.debug_goto(LevelId::Mistwood);
        (g.p.x, g.p.y) = g.start;
        g.banner_t = 0.0;
        idle(&mut g, 60);
        save(&mut g, scr, "act3_town");
        g.debug_talk(Role::Hunter);
        save(&mut g, scr, "act3_dialog");
        g.dialog = None;
        if let Some((x, y)) = g.bot_target().map(|t| (t.0, t.1)) {
            g.debug_place_near(x, y, 4.0);
            idle(&mut g, 40);
            save(&mut g, scr, "act3_wilds");
        }
        // (The dungeons and heralds are staged with the others; here, the count's later forms.)
        let k = crate::world::CASTLE;
        g.debug_goto(LevelId::Dungeon(k, DUNGEONS[k].floors - 1));
        g.p.base_hp = 9999.0;
        g.p.recalc();
        g.p.hp = 9999.0;
        g.debug_near_boss();
        idle(&mut g, 20);
        // The count's mist and bat forms.
        if let Some(i) = g.mobs.iter().position(|m| m.kind == crate::mobs::Kind::Vardak) {
            g.mobs[i].hp = g.mobs[i].max_hp * 0.5;
            g.mobs[i].special2 = 0.0;
            for _ in 0..30 {
                g.p.hp = 9999.0;
                g.update(&Input::default());
                g.sfx.clear();
            }
            save(&mut g, scr, "vardak_mist");
            g.mobs[i].hp = g.mobs[i].max_hp * 0.2;
            for _ in 0..60 {
                g.p.hp = 9999.0;
                g.update(&Input::default());
                g.sfx.clear();
            }
            save(&mut g, scr, "vardak_bat");
        }
    }
    // The PortMaster screenshot (port/screenshot.png): a level 42 Inquisitor lashing into a pack on the Sunken Reach.
    {
        use crate::skills::{Class, Skill};
        let mut g = Game::new(7, h);
        g.set_class(Class::Inquisitor);
        g.act_start(4);
        g.p.skills.primary = Skill::CenserStrike;
        g.p.skills.secondary = Skill::ChainLash;
        g.banner_t = 0.0;
        g.message = None;
        idle(&mut g, 30);
        // A pack: the monster with the most others close around it.
        let pack = (0..g.mobs.len())
            .filter(|&i| g.mobs[i].alive() && !crate::breakables::is_prop(g.mobs[i].kind))
            .max_by_key(|&i| g.mobs.iter().filter(|m| m.alive() && (m.x - g.mobs[i].x).powi(2) + (m.y - g.mobs[i].y).powi(2) < 9.0).count())
            .map(|i| (g.mobs[i].x, g.mobs[i].y));
        if let Some((x, y)) = pack {
            g.debug_place_near(x, y, 4.0);
            g.p.base_hp += 4000.0;
            g.p.recalc();
            g.p.hp = g.p.max_hp * 0.8;
            idle(&mut g, 30);
            for k in 0..3 {
                let t = g.bot_target().map(|t| (t.0, t.1)).unwrap_or((x, y));
                g.p.cast_cd = 0.0;
                g.p.mana = g.p.max_mana * 0.6;
                g.cast_skill(if k == 1 { Skill::ChainLash } else { Skill::CenserStrike }, t.0, t.1);
                idle(&mut g, if k == 2 { 17 } else { 30 });
            }
            g.message = None;
            g.pickups.clear();
            g.floaters.clear();
            save(&mut g, scr, "port_screenshot");
        }
    }
    // The endgame: the brazier and the Riftwarden in Windward Anchorage, and an Ash Rift with its guardian.
    {
        let mut g = Game::new(7, h);
        g.act_start(5);
        g.quest.stage6 = 3;
        g.debug_goto(LevelId::Heavens);
        (g.p.x, g.p.y) = g.start;
        g.banner_t = 0.0;
        g.message = None;
        idle(&mut g, 30);
        save(&mut g, scr, "endgame_town");
        if let Some(i) = g.npcs.iter().position(|n| n.role == Role::Riftwarden) {
            g.dialog = g.endgame_dialog(Role::Riftwarden);
            if let Some(d) = g.dialog.as_mut() {
                d.page = d.pages.len() - 1;
                d.refresh_options();
            }
            let _ = i;
            save(&mut g, scr, "endgame_riftwarden");
            g.dialog = None;
        }
        g.p.ember_points = 3;
        g.p.base_hp += 4000.0;
        g.p.recalc();
        g.p.hp = g.p.max_hp;
        g.open_rift(6);
        g.banner_t = 0.0;
        if let Some((x, y)) = g.bot_target().map(|t| (t.0, t.1)) {
            g.debug_place_near(x, y, 4.0);
        }
        idle(&mut g, 60);
        save(&mut g, scr, "endgame_rift");
        let need = g.rift.as_ref().map_or(0.0, |r| r.needed);
        for _ in 0..(need as usize + 1) {
            g.rift_kill(crate::mobs::Rank::Normal, false);
        }
        idle(&mut g, 90);
        save(&mut g, scr, "endgame_guardian");
    }
    // Act 1's areas (areas.rs): each one where you come in, and the Barrow Fields' whole map.
    {
        let mut g = Game::new(7, h);
        g.p.base_hp = 9999.0;
        g.p.recalc();
        g.p.hp = 9999.0;
        for a in crate::areas::AREAS.iter().filter(|a| a.act == 0) {
            g.debug_goto(LevelId::Area(0, a.n));
            g.banner_t = 0.0;
            g.event_cd = 9999.0;
            g.message = None;
            idle(&mut g, 20);
            save(&mut g, scr, &format!("area_{}", a.n));
        }
        // Acts 2-6: two areas each.
        for act in 1..6u8 {
            for n in [1u8, 3] {
                g.debug_goto(LevelId::Area(act, n));
                g.banner_t = 0.0;
                g.event_cd = 9999.0;
                g.message = None;
                idle(&mut g, 20);
                save(&mut g, scr, &format!("area_{act}_{n}"));
            }
        }
        g.debug_goto(LevelId::Area(0, 2));
        g.banner_t = 0.0;
        for e in g.explored.iter_mut() {
            *e = true;
        }
        g.show_map = true;
        idle(&mut g, 2);
        save(&mut g, scr, "area_map");
        g.show_map = false;
        g.debug_goto(LevelId::Overworld);
        let exit = g.portals.iter().find(|p| p.kind == crate::world::PortalKind::Exit(1)).map(|p| (p.x, p.y));
        if let Some((x, y)) = exit {
            (g.p.x, g.p.y) = (x + 0.5, y + 3.0);
            g.banner_t = 0.0;
            idle(&mut g, 20);
            save(&mut g, scr, "area_exit");
        }
        // Co-op (party.rs): three allies beside you in the wilds, monsters coming.
        g.debug_goto(LevelId::Area(0, 1));
        for (n, c) in [crate::skills::Class::Valkyrie, crate::skills::Class::Druid, crate::skills::Class::Inventor].into_iter().enumerate() {
            g.add_ally(c, ["BRYNJA", "ROWAN", "ADA"][n]);
        }
        g.party_level = g.level;
        g.banner_t = 0.0;
        g.message = None;
        g.notice = None;
        idle(&mut g, 40);
        save(&mut g, scr, "coop_party");
        // Chat (online.rs): the log, and a line being typed.
        g.chat_line("ROWAN JOINED".into());
        g.chat_line("BRYNJA: READY WHEN YOU ARE".into());
        g.chat_line("HERO: TO THE CRYPT, STAY CLOSE".into());
        g.draw(scr);
        crate::online::draw_chat(scr, &g, &Some("ON MY WAY".into()));
        write_bmp(&format!("{d}/coop_chat.bmp"), scr).expect("write snapshot");
        g.chat_log.clear();
        // Giving (inventory.rs): the bag open beside an ally, GIVE lit.
        let keep_bag = g.p.gear.bag.clone();
        let mut grng = crate::rng::Rng::new(11);
        g.p.gear.bag[0] = Some(crate::items::roll(6, crate::items::Rarity::Rare, &mut grng));
        g.update(&Input { inv: true, ..Input::default() });
        if let Some(ui) = g.inv.as_mut() {
            ui.sel = crate::inventory::Cell::Bag(0);
        }
        save(&mut g, scr, "coop_give");
        g.update(&Input { potion_hp: true, ..Input::default() });
        save(&mut g, scr, "coop_gave");
        g.inv = None;
        g.p.gear.bag = keep_bag;
        g.allies.clear();
        // Water and lava (liquid.rs): stand by the first pool found.
        for (id, name) in [
            (LevelId::Area(0, 1), "liquid_water"),
            (LevelId::Area(2, 1), "liquid_murky"),
            (LevelId::Dungeon(crate::world::SANCTUM, 0), "liquid_lava"),
            (LevelId::Area(6, 1), "liquid_churn"),
        ] {
            g.debug_goto(id);
            let (w, h) = (g.d.w, g.d.h);
            let wet = |x: i32, y: i32| (-2..=2).flat_map(|dy| (-2..=2).map(move |dx| (dx, dy))).filter(|&(dx, dy)| g.d.liquid_at(x + dx, y + dy) != 0).count();
            let spot = (0..h).flat_map(|y| (0..w).map(move |x| (x, y))).filter(|&(x, y)| g.d.liquid_at(x, y) != 0).max_by_key(|&(x, y)| wet(x, y));
            let Some((lx, ly)) = spot else {
                println!("{name}: no pool on this map");
                continue;
            };
            let stand = (3..9).flat_map(|r| [(lx + r, ly + r), (lx, ly + r + 1), (lx + r, ly), (lx - r, ly + r), (lx + r, ly - r)]).find(|&(x, y)| !g.d.blocked(x as f32 + 0.5, y as f32 + 0.5, 0.4));
            if let Some((x, y)) = stand {
                (g.p.x, g.p.y) = (x as f32 + 0.5, y as f32 + 0.5);
            }
            g.mobs.retain(|m| (m.x - g.p.x).powi(2) + (m.y - g.p.y).powi(2) > 144.0);
            g.banner_t = 0.0;
            g.event_cd = 9999.0;
            g.message = None;
            g.notice = None;
            g.light_ready = false;
            idle(&mut g, 30);
            save(&mut g, scr, name);
        }
    }
    // The Ember Wyrm's lair (dragon.rs): asleep on its hoard, then awake; and some random errands (errands.rs).
    {
        let mut g = Game::new(7, h);
        g.p.base_hp = 9999.0;
        g.p.recalc();
        g.p.hp = 9999.0;
        g.debug_goto(crate::areas::dungeon_home(crate::world::WYRM));
        g.banner_t = 0.0;
        g.event_cd = 9999.0;
        if let Some((x, y)) = g.portals.iter().find(|p| p.kind == crate::world::PortalKind::Entrance(crate::world::WYRM)).map(|p| (p.x, p.y)) {
            g.mobs.retain(|m| (m.x - x).powi(2) + (m.y - y).powi(2) > 100.0);
            (g.p.x, g.p.y) = (x + 1.0, y + 3.0);
            g.message = None;
            idle(&mut g, 20);
            save(&mut g, scr, "wyrm_cave");
        }
        g.debug_goto(LevelId::Dungeon(crate::world::WYRM, 0));
        g.banner_t = 0.0;
        g.event_cd = 9999.0;
        if let Some((x, y)) = g.mobs.iter().find(|m| m.kind == crate::mobs::Kind::FireWyrm).map(|m| (m.x, m.y)) {
            (g.p.x, g.p.y) = (x + 5.5, y + 3.0);
            g.p.running = false;
            g.message = None;
            idle(&mut g, 30);
            g.grab_hoard(180);
            g.wyrm_noise = 55.0;
            idle(&mut g, 2);
            save(&mut g, scr, "wyrm_asleep");
            g.wyrm_noise = 200.0;
            idle(&mut g, 70);
            save(&mut g, scr, "wyrm_awake");
        }
        // Errands: force a few kinds in the Rotwood and show them.
        for (n, kind) in [(3u8, crate::errands::ErrandKind::Totem), (4, crate::errands::ErrandKind::Siege), (5, crate::errands::ErrandKind::Bounty)] {
            g.debug_goto(LevelId::Area(0, n));
            g.banner_t = 0.0;
            g.event_cd = 9999.0;
            if let Some(i) = g.errands.iter().position(|e| e.level == LevelId::Area(0, n)) {
                g.errands[i].kind = kind;
                g.errands[i].state = 0;
                g.errands[i].got = 0;
                g.mobs.retain(|m| m.errand == 0);
                g.debug_place_errand(i);
                let (x, y) = g.errands[i].spot;
                g.mobs.retain(|m| m.errand != 0 || (m.x - x).powi(2) + (m.y - y).powi(2) > 144.0);
                (g.p.x, g.p.y) = (x + 4.0, y + 1.0);
                if g.d.blocked(g.p.x, g.p.y, 0.4) {
                    g.debug_place_near(x, y, 4.0);
                }
                g.message = None;
                idle(&mut g, 30);
                save(&mut g, scr, &format!("errand_{}", n));
            }
        }
    }
    // Set pieces (features.rs): the burning barn, the goblin market, an ash storm, the thin ice, the Jarl's
    // longhall, the frozen merchant, the yeti cub; and Act 2's frost shrine.
    {
        let mut g = Game::new(7, h);
        g.p.base_hp = 9999.0;
        g.p.recalc();
        g.p.hp = 9999.0;
        let near_npc = |g: &mut Game, role: Role, dx: f32, dy: f32| {
            if let Some((x, y)) = g.npcs.iter().find(|n| n.role == role).map(|n| (n.x, n.y)) {
                (g.p.x, g.p.y) = (x + dx, y + dy);
                if g.d.blocked(g.p.x, g.p.y, 0.4) {
                    g.debug_place_near(x, y, 3.0);
                }
            }
        };
        for (id, role, name) in [
            (crate::features::BARN, Role::Rescue(0), "feat_barn"),
            (crate::features::MARKET, Role::GoblinTrader, "feat_market"),
            (crate::features::HALL, Role::Jarl, "feat_hall"),
            (crate::features::CUB, Role::YetiCub, "feat_cub"),
        ] {
            g.debug_goto(id);
            g.banner_t = 0.0;
            g.event_cd = 9999.0;
            near_npc(&mut g, role, 3.0, 2.5);
            g.mobs.retain(|m| m.neutral > 0 || (m.x - g.p.x).powi(2) + (m.y - g.p.y).powi(2) > 100.0);
            g.message = None;
            idle(&mut g, 40);
            save(&mut g, scr, name);
        }
        g.debug_goto(crate::features::MERCHANT);
        g.banner_t = 0.0;
        g.event_cd = 9999.0;
        if let Some((x, y)) = g.mobs.iter().find(|m| m.kind == crate::mobs::Kind::IceBlock).map(|m| (m.x, m.y)) {
            g.mobs.retain(|m| m.kind == crate::mobs::Kind::IceBlock || (m.x - x).powi(2) + (m.y - y).powi(2) > 100.0);
            g.debug_place_near(x, y, 3.0);
            g.message = None;
            idle(&mut g, 20);
            save(&mut g, scr, "feat_merchant");
        }
        g.debug_goto(crate::features::LAKE);
        g.banner_t = 0.0;
        g.event_cd = 9999.0;
        let lake = g.feats.ice.lake.iter().position(|l| *l);
        if let Some(i) = lake {
            let w = g.feats.ice.w;
            let _ = i;
            let tiles: Vec<usize> = (0..g.feats.ice.lake.len()).filter(|&k| g.feats.ice.lake[k]).collect();
            let n = tiles.len() as f32;
            let (x, y) = (tiles.iter().map(|&k| (k as i32 % w) as f32).sum::<f32>() / n + 0.5, tiles.iter().map(|&k| (k as i32 / w) as f32).sum::<f32>() / n + 0.5);
            g.mobs.retain(|m| (m.x - x).powi(2) + (m.y - y).powi(2) > 64.0);
            (g.p.x, g.p.y) = (x, y);
            for k in 0..g.feats.ice.stress.len() {
                if g.feats.ice.lake[k] {
                    let (tx, ty) = ((k as i32 % w) as f32, (k as i32 / w) as f32);
                    let d = ((tx - x).powi(2) + (ty - y).powi(2)).sqrt();
                    g.feats.ice.stress[k] = (0.95 - d * 0.1).max(0.0);
                    if d < 1.5 && (tx as i32 + ty as i32) % 3 == 0 && d > 0.9 {
                        g.feats.ice.holes.push((tx as i32, ty as i32));
                    }
                }
            }
            g.message = None;
            idle(&mut g, 10);
            save(&mut g, scr, "feat_ice");
        }
        g.debug_goto(LevelId::Area(0, 1));
        g.banner_t = 0.0;
        g.event_cd = 9999.0;
        g.start_storm();
        idle(&mut g, 60);
        save(&mut g, scr, "feat_storm");
    }
    // Act 3's set pieces (mist.rs): the Bog Witch, the wolf moon, the shade, a bell, a bride, the manor, the tomb.
    {
        let mut g = Game::new(7, h);
        g.p.base_hp = 9999.0;
        g.p.recalc();
        g.p.hp = 9999.0;
        let quiet = |g: &mut Game| {
            g.banner_t = 0.0;
            g.event_cd = 9999.0;
            g.feats.shade_cd = 9999.0;
            g.feats.moon_cd = 9999.0;
            g.message = None;
        };
        g.debug_goto(crate::mist::WITCH);
        quiet(&mut g);
        if let Some((x, y)) = g.npcs.iter().find(|n| n.role == Role::BogWitch).map(|n| (n.x, n.y)) {
            g.mobs.retain(|m| (m.x - x).powi(2) + (m.y - y).powi(2) > 144.0);
            (g.p.x, g.p.y) = (x + 1.5, y + 1.0);
            idle(&mut g, 10);
            g.dialog = Some(g.witch_dialog());
            save(&mut g, scr, "mist_witch");
            g.dialog = None;
        }
        g.debug_goto(LevelId::Area(2, 2));
        quiet(&mut g);
        g.start_moon();
        idle(&mut g, 70);
        save(&mut g, scr, "mist_moon");
        g.feats.moon = 0.0;
        g.mobs.retain(|m| m.kind != crate::mobs::Kind::Werewolf);
        g.feats.shade_cd = 0.0;
        idle(&mut g, 50);
        save(&mut g, scr, "mist_shade");
        let (bx, by) = g.feats.bell_spot[1];
        if bx > 0.0 {
            g.mobs.retain(|m| (m.x - bx).powi(2) + (m.y - by).powi(2) > 144.0 || m.kind == crate::mobs::Kind::Shade);
            g.mobs.retain(|m| m.kind != crate::mobs::Kind::Shade);
            (g.p.x, g.p.y) = (bx + 1.5, by + 0.5);
            quiet(&mut g);
            idle(&mut g, 30);
            save(&mut g, scr, "mist_bell");
        }
        let brides = crate::mist::bride_areas(g.world_seed, 0);
        g.debug_goto(LevelId::Area(2, brides[0]));
        quiet(&mut g);
        if let Some((x, y)) = g.mobs.iter().find(|m| m.kind == crate::mobs::Kind::Bride).map(|m| (m.x, m.y)) {
            g.debug_place_near(x, y, 4.0);
            idle(&mut g, 40);
            save(&mut g, scr, "mist_bride");
        }
        g.debug_goto(crate::mist::tomb_area(g.world_seed, 0));
        quiet(&mut g);
        let (tx, ty) = g.feats.tomb_spot;
        if tx > 0.0 {
            g.debug_place_near(tx, ty, 4.5);
            idle(&mut g, 40);
            save(&mut g, scr, "mist_tomb");
        }
        g.debug_goto(LevelId::Dungeon(crate::world::MANOR, 0));
        quiet(&mut g);
        if let Some((x, y)) = g.mobs.iter().find(|m| m.kind == crate::mobs::Kind::Elspeth).map(|m| (m.x, m.y)) {
            g.debug_place_near(x, y, 4.0);
            idle(&mut g, 40);
            save(&mut g, scr, "mist_manor");
        }
    }
    // Act 4's set pieces (gears.rs): a gear, the brass knight at your side, the court, the scrapyard, the vault.
    {
        let mut g = Game::new(7, h);
        g.p.base_hp = 9999.0;
        g.p.recalc();
        g.p.hp = 9999.0;
        let quiet = |g: &mut Game| {
            g.banner_t = 0.0;
            g.event_cd = 9999.0;
            g.message = None;
        };
        g.debug_goto(LevelId::Area(3, 1));
        quiet(&mut g);
        if let Some((x, y)) = g.pickups.iter().find(|k| matches!(k.kind, crate::game::Drop::Gear(_))).map(|k| (k.x, k.y)) {
            g.mobs.retain(|m| (m.x - x).powi(2) + (m.y - y).powi(2) > 100.0);
            g.debug_place_near(x, y, 2.5);
            idle(&mut g, 20);
            save(&mut g, scr, "gear_gear");
        }
        for k in 0..5 {
            g.pick_gear(k);
        }
        quiet(&mut g);
        idle(&mut g, 60);
        save(&mut g, scr, "gear_knight");
        g.debug_goto(crate::gears::COURT);
        quiet(&mut g);
        if let Some((x, y)) = g.npcs.iter().find(|n| n.role == Role::Magistrate).map(|n| (n.x, n.y)) {
            (g.p.x, g.p.y) = (x + 1.5, y + 2.5);
            idle(&mut g, 10);
            g.dialog = None;
            g.court_act(2);
            save(&mut g, scr, "gear_court");
            g.dialog = None;
        }
        g.debug_goto(crate::gears::SCRAPYARD);
        quiet(&mut g);
        if let Some((x, y)) = g.mobs.iter().find(|m| m.kind == crate::mobs::Kind::ScrapPile).map(|m| (m.x, m.y)) {
            g.debug_place_near(x, y, 3.0);
            idle(&mut g, 30);
            save(&mut g, scr, "gear_scrap");
        }
        g.debug_goto(crate::gears::VAULT);
        quiet(&mut g);
        let (dx, dy) = g.feats.vault_door;
        if dx > 0 {
            g.mobs.retain(|m| m.kind == crate::mobs::Kind::Automaton || (m.x - dx as f32).powi(2) + (m.y - dy as f32).powi(2) > 25.0 || m.kind == crate::mobs::Kind::Marshal);
            (g.p.x, g.p.y) = (dx as f32 + 1.5, dy as f32 + 4.0);
            if let Some(c) = g.clocks.iter_mut().find(|c| (c.y - dy as f32 - 2.5).abs() < 0.2) {
                c.field = 6.0;
            }
            idle(&mut g, 20);
            save(&mut g, scr, "gear_vault");
        }
        g.debug_goto(LevelId::Dungeon(crate::world::SCRAPHEAP, 1));
        quiet(&mut g);
        if g.debug_near_boss() {
            idle(&mut g, 40);
            save(&mut g, scr, "gear_golem");
        }
    }
    // Act 5's set pieces (reef.rs): a tide chest, the choir's whirlpool, the kraken's arm, a bottle, Old Barnacle.
    {
        let mut g = Game::new(7, h);
        g.p.base_hp = 9999.0;
        g.p.recalc();
        g.p.hp = 9999.0;
        let quiet = |g: &mut Game| {
            g.banner_t = 0.0;
            g.event_cd = 9999.0;
            g.message = None;
        };
        g.debug_goto(LevelId::Area(4, 1));
        quiet(&mut g);
        if let Some((x, y)) = g.pickups.iter().find(|k| matches!(k.kind, crate::game::Drop::TideChest)).map(|k| (k.x, k.y)) {
            g.mobs.retain(|m| (m.x - x).powi(2) + (m.y - y).powi(2) > 100.0);
            g.debug_place_near(x, y, 2.5);
            idle(&mut g, 20);
            save(&mut g, scr, "reef_chest");
        }
        if let Some((x, y)) = g.pickups.iter().find(|k| matches!(k.kind, crate::game::Drop::Bottle(_))).map(|k| (k.x, k.y)) {
            g.debug_place_near(x, y, 2.5);
            idle(&mut g, 20);
            save(&mut g, scr, "reef_bottle");
        }
        g.debug_goto(crate::reef::CHOIR);
        quiet(&mut g);
        let (x, y) = g.feats.choir_spot;
        if x > 0.0 {
            g.debug_place_near(x, y, 4.0);
            idle(&mut g, 40);
            save(&mut g, scr, "reef_choir");
        }
        g.debug_goto(crate::reef::KRAKEN);
        quiet(&mut g);
        let (x, y) = g.feats.kraken_spot;
        if x > 0.0 {
            g.mobs.retain(|m| m.kind == crate::mobs::Kind::KrakenArm || (m.x - x).powi(2) + (m.y - y).powi(2) > 64.0);
            g.debug_place_near(x, y, 3.5);
            idle(&mut g, 40);
            save(&mut g, scr, "reef_kraken");
        }
        g.debug_goto(LevelId::Dungeon(crate::world::GROTTO, 1));
        quiet(&mut g);
        if g.debug_near_boss() {
            idle(&mut g, 40);
            save(&mut g, scr, "reef_barnacle");
        }
    }
    // Act 6's set pieces (isles.rs): stepping stones, the storm relic, the fallen star, a singer, the sanctum,
    // a crate, the Astronomer.
    {
        let mut g = Game::new(7, h);
        g.p.base_hp = 9999.0;
        g.p.recalc();
        g.p.hp = 9999.0;
        let quiet = |g: &mut Game| {
            g.banner_t = 0.0;
            g.event_cd = 9999.0;
            g.message = None;
            g.wind_t = 9999.0;
        };
        g.debug_goto(crate::isles::DRIFTING);
        quiet(&mut g);
        if let Some(s) = g.feats.stones.iter().find(|s| s.level == crate::isles::DRIFTING).cloned() {
            g.mobs.retain(|m| (m.x - s.x as f32).powi(2) + (m.y - s.y as f32).powi(2) > 150.0);
            (g.p.x, g.p.y) = (s.x as f32 + 0.5, s.y as f32 + 0.5);
            idle(&mut g, 8);
            save(&mut g, scr, "isle_hop");
        }
        g.debug_goto(crate::isles::STORMFIELDS);
        quiet(&mut g);
        let (rx, ry) = g.feats.relic_spot;
        if rx > 0.0 {
            g.debug_place_near(rx, ry, 2.5);
            idle(&mut g, 10);
            save(&mut g, scr, "isle_relic");
            g.take_relic();
            g.dialog = None;
            idle(&mut g, 2);
            let c = g.feats.cells[0];
            g.mobs.retain(|m| (m.x - c.0).powi(2) + (m.y - c.1).powi(2) > 100.0);
            g.debug_place_near(c.0, c.1, 1.0);
            idle(&mut g, 40);
            save(&mut g, scr, "isle_storm");
        }
        let (star, singers, cargo) = crate::isles::rolls(g.world_seed, g.quest.difficulty);
        g.debug_goto(LevelId::Area(5, star));
        quiet(&mut g);
        if let Some((x, y)) = g.star_here() {
            g.debug_place_near(x, y, 5.0);
            idle(&mut g, 30);
            save(&mut g, scr, "isle_star");
        }
        g.debug_goto(LevelId::Area(5, singers[0]));
        quiet(&mut g);
        if let Some((x, y)) = g.pickups.iter().find(|k| matches!(k.kind, crate::game::Drop::Singer(_))).map(|k| (k.x, k.y)) {
            g.mobs.retain(|m| (m.x - x).powi(2) + (m.y - y).powi(2) > 100.0);
            g.debug_place_near(x, y, 2.5);
            idle(&mut g, 20);
            save(&mut g, scr, "isle_singer");
        }
        g.debug_goto(LevelId::Area(5, cargo[0]));
        quiet(&mut g);
        if let Some((x, y)) = g.pickups.iter().find(|k| matches!(k.kind, crate::game::Drop::Cargo(_))).map(|k| (k.x, k.y)) {
            g.mobs.retain(|m| (m.x - x).powi(2) + (m.y - y).powi(2) > 100.0);
            g.debug_place_near(x, y, 2.5);
            idle(&mut g, 20);
            save(&mut g, scr, "isle_cargo");
        }
        g.debug_goto(crate::isles::HALO);
        quiet(&mut g);
        g.feats.singers = 7;
        g.isles_enter();
        g.dialog = None;
        let (x, y) = g.feats.sanctum_spot;
        if g.feats.sanctum == 1 {
            g.debug_place_near(x, y, 5.0);
            idle(&mut g, 20);
            save(&mut g, scr, "isle_sanctum");
        }
        g.debug_goto(LevelId::Dungeon(crate::world::OBSERVATORY, 1));
        quiet(&mut g);
        if g.debug_near_boss() {
            idle(&mut g, 40);
            save(&mut g, scr, "isle_astronomer");
        }
    }
    // The all-act systems (extras.rs): the Arena Master and a rival in town, the rival's duel, a caravan, an
    // arena wave, and the bestiary on the map.
    {
        let mut g = Game::new(7, h);
        g.p.base_hp = 9999.0;
        g.p.recalc();
        g.p.hp = 9999.0;
        g.p.clvl = 12;
        let quiet = |g: &mut Game| {
            g.banner_t = 0.0;
            g.event_cd = 9999.0;
            g.message = None;
        };
        g.ex.rival_state = 1;
        g.ex.rival_next = 4;
        g.debug_goto(LevelId::Overworld);
        quiet(&mut g);
        if let Some((x, y)) = g.npcs.iter().find(|n| n.role == Role::ArenaMaster).map(|n| (n.x, n.y)) {
            (g.p.x, g.p.y) = (x + 1.5, y + 1.5);
            idle(&mut g, 10);
            save(&mut g, scr, "extra_town");
        }
        g.rival_answer(true);
        let at = g.ex.rival_area.unwrap();
        g.debug_goto(at);
        quiet(&mut g);
        if let Some((x, y)) = g.mobs.iter().find(|m| m.kind == crate::mobs::Kind::Rival).map(|m| (m.x, m.y)) {
            g.debug_place_near(x, y, 3.5);
            idle(&mut g, 60);
            save(&mut g, scr, "extra_rival");
        }
        g.debug_goto(LevelId::Area(0, 3));
        quiet(&mut g);
        g.ex.caravan_cd = 0.0;
        g.place_caravan();
        g.message = None;
        if let Some((x, y)) = g.npcs.iter().find(|n| n.role == Role::Caravan).map(|n| (n.x, n.y)) {
            g.debug_place_near(x, y, 2.5);
            idle(&mut g, 20);
            save(&mut g, scr, "extra_caravan");
        }
        g.debug_goto(LevelId::Overworld);
        g.arena_choice(0);
        idle(&mut g, 260);
        save(&mut g, scr, "extra_arena");
        for (k, n) in [(crate::mobs::Kind::Zombie, 260), (crate::mobs::Kind::Skeleton, 1200), (crate::mobs::Kind::Wolf, 60), (crate::mobs::Kind::Goblin, 14)] {
            for _ in 0..n {
                g.bestiary_kill(k, 0.0, 0.0);
            }
        }
        g.debug_goto(LevelId::Area(0, 1));
        quiet(&mut g);
        g.floaters.clear();
        g.show_map = true;
        idle(&mut g, 2);
        save(&mut g, scr, "extra_bestiary");
        g.show_map = false;
    }
    // The loading card (main.rs travels a frame late behind it).
    {
        let mut g = Game::new(7, h);
        g.defer_travel = true;
        g.debug_goto(LevelId::Area(0, 1));
        if let Some((x, y)) = g.portals.iter().find(|p| matches!(p.kind, crate::world::PortalKind::Exit(_))).map(|p| (p.x, p.y)) {
            (g.p.x, g.p.y) = (x, y);
            g.portal_cd = 0.0;
            g.portal_armed = true;
            g.update(&crate::game::Input::default());
            save(&mut g, scr, "loading_card");
        }
    }
    // Act 7, the Churning Chaos (chaos.rs): Stillhold, the Breach and an anchor stone, the Drift of Worlds,
    // the Elemental Tangle, a surge coming and the land after it.
    {
        let mut g = Game::new(7, h);
        g.act_start(6);
        g.p.base_hp = 99999.0;
        g.p.recalc();
        g.p.hp = g.p.max_hp;
        let quiet = |g: &mut Game| {
            g.banner_t = 0.0;
            g.event_cd = 9999.0;
            g.message = None;
            g.feats.surge_t = 9999.0;
        };
        quiet(&mut g);
        idle(&mut g, 10);
        save(&mut g, scr, "churn_town");
        g.debug_goto(LevelId::Area(6, 1));
        quiet(&mut g);
        if let Some(a) = g.feats.anchors.iter().find(|a| a.level == g.level).cloned() {
            g.mobs.retain(|m| (m.x - a.x).powi(2) + (m.y - a.y).powi(2) > 144.0);
            (g.p.x, g.p.y) = (a.x + 2.5, a.y + 2.5);
            idle(&mut g, 10);
            save(&mut g, scr, "churn_anchor");
            (g.p.x, g.p.y) = (a.x, a.y);
            idle(&mut g, 4);
            (g.p.x, g.p.y) = (a.x + 2.5, a.y + 2.5);
            g.message = None;
            g.floaters.clear();
            idle(&mut g, 30);
            save(&mut g, scr, "churn_anchor_lit");
        }
        g.debug_goto(LevelId::Area(6, 2));
        quiet(&mut g);
        g.mobs.retain(|m| (m.x - g.p.x).powi(2) + (m.y - g.p.y).powi(2) > 100.0);
        idle(&mut g, 20);
        save(&mut g, scr, "churn_drift");
        g.debug_goto(LevelId::Area(6, 3));
        quiet(&mut g);
        g.mobs.retain(|m| (m.x - g.p.x).powi(2) + (m.y - g.p.y).powi(2) > 100.0);
        idle(&mut g, 20);
        save(&mut g, scr, "churn_tangle");
        g.feats.surge_t = 0.01;
        idle(&mut g, 60);
        save(&mut g, scr, "churn_surge_warn");
        idle(&mut g, 160);
        g.message = None;
        save(&mut g, scr, "churn_surge_after");
    }
    // Act 7's monsters and heralds (churnfolk.rs): a line-up, a riftmaw, and the three bosses.
    {
        use crate::mobs::{Kind, Mob};
        let mut g = Game::new(7, h);
        g.act_start(6);
        g.p.base_hp = 99999.0;
        g.p.recalc();
        g.p.hp = g.p.max_hp;
        let quiet = |g: &mut Game| {
            g.banner_t = 0.0;
            g.event_cd = 9999.0;
            g.message = None;
            g.feats.surge_t = 9999.0;
        };
        g.debug_goto(LevelId::Area(6, 5));
        quiet(&mut g);
        g.mobs.clear();
        let (px, py) = (g.p.x, g.p.y);
        let line: [(Kind, u8); 9] = [(Kind::ChaosToad, 0), (Kind::ChaosToad, 1), (Kind::ChaosToad, 2), (Kind::ChaosToad, 3), (Kind::Unmade, 1), (Kind::ChaosKnight, 0), (Kind::ChaosBlob, 0), (Kind::ChaosBlob, 1), (Kind::ChaosBlob, 2)];
        for (k, (kind, form)) in line.iter().enumerate() {
            let (x, y) = (px - 4.0 + (k % 5) as f32 * 2.0, py - 3.0 + (k / 5) as f32 * 2.5);
            if g.d.blocked(x, y, 0.3) {
                continue;
            }
            let mut m = Mob::new(*kind, x, y, g.tier, &mut g.rng);
            m.form = *form;
            m.cue = 1;
            g.mobs.push(m);
        }
        idle(&mut g, 2);
        save(&mut g, scr, "churn_monsters");
        g.debug_goto(LevelId::Area(6, 4));
        quiet(&mut g);
        if let Some((x, y)) = g.mobs.iter().find(|m| m.kind == Kind::Riftmaw).map(|m| (m.x, m.y)) {
            g.mobs.retain(|m| m.kind == Kind::Riftmaw || (m.x - x).powi(2) + (m.y - y).powi(2) > 100.0);
            g.debug_place_near(x, y, 5.0);
            idle(&mut g, 10);
            save(&mut g, scr, "churn_riftmaw");
        }
        for (k, name) in [(crate::world::CATHEDRAL, "churn_architect"), (crate::world::WARREN, "churn_grumbleguts"), (crate::world::MIRRORS, "churn_mirrorabbot"), (crate::world::EYE, "churn_ylgrath")] {
            let last = crate::world::DUNGEONS[k].floors - 1;
            g.debug_goto(LevelId::Dungeon(k, last));
            quiet(&mut g);
            if g.debug_near_boss() {
                idle(&mut g, 70);
                g.message = None;
                save(&mut g, scr, name);
            }
        }
        // Ylgrath's own shape (his last fifth), and his throne's way in, out in the Eye of the Churn.
        if let Some(i) = g.mobs.iter().position(|m| m.kind == Kind::Ylgrath && m.alive()) {
            g.mobs[i].form = crate::churnfolk::YLGRATH_FORMS.len() as u8;
            g.mobs[i].special2 = 99.0;
            g.mobs[i].hp = g.mobs[i].max_hp * 0.15;
            idle(&mut g, 40);
            g.message = None;
            save(&mut g, scr, "churn_ylgrath_storm");
        }
        g.debug_goto(LevelId::Area(6, 6));
        quiet(&mut g);
        if let Some((x, y)) = g.portals.iter().find(|p| p.kind == crate::world::PortalKind::Entrance(crate::world::EYE)).map(|p| (p.x, p.y)) {
            g.mobs.retain(|m| (m.x - x).powi(2) + (m.y - y).powi(2) > 144.0);
            g.debug_place_near(x, y + 2.5, 1.0);
            idle(&mut g, 10);
            g.message = None;
            save(&mut g, scr, "churn_throne_door");
        }
        // Stage 4 (churnside.rs): the vault's coffers and its Dice-Saint, the roulette, a gravity well, the
        // Wandering Room and an echo.
        g.debug_goto(LevelId::Dungeon(crate::world::VAULT, 0));
        quiet(&mut g);
        if let Some((x, y)) = g.mobs.iter().find(|m| m.kind == Kind::Coffer).map(|m| (m.x, m.y)) {
            g.mobs.retain(|m| m.kind == Kind::Coffer || (m.x - x).powi(2) + (m.y - y).powi(2) > 144.0);
            g.debug_place_near(x, y, 2.5);
            idle(&mut g, 10);
            g.message = None;
            save(&mut g, scr, "churn_vault");
        }
        g.debug_goto(LevelId::Dungeon(crate::world::VAULT, crate::world::DUNGEONS[crate::world::VAULT].floors - 1));
        quiet(&mut g);
        if g.debug_near_boss() {
            idle(&mut g, 90);
            g.message = None;
            save(&mut g, scr, "churn_dicesaint");
        }
        g.debug_goto(crate::churnside::TANGLE);
        quiet(&mut g);
        if let Some((_, x, y)) = g.feats.roulette {
            g.mobs.retain(|m| (m.x - x).powi(2) + (m.y - y).powi(2) > 144.0);
            g.feats.roulette_cd = 999.0;
            g.debug_place_near(x, y + 2.0, 1.0);
            idle(&mut g, 10);
            g.message = None;
            save(&mut g, scr, "churn_roulette");
        }
        g.debug_goto(crate::churnside::DRIFT);
        quiet(&mut g);
        if let Some(&(x, y)) = g.wells_here().first() {
            g.mobs.retain(|m| (m.x - x).powi(2) + (m.y - y).powi(2) > 144.0);
            g.debug_place_near(x + 3.0, y, 1.0);
            idle(&mut g, 20);
            g.message = None;
            save(&mut g, scr, "churn_well");
        }
        g.feats.wander_done = false;
        g.feats.wander_area = 2;
        g.debug_goto(LevelId::Area(6, 1));
        g.debug_goto(crate::churnside::DRIFT);
        quiet(&mut g);
        if let Some((x, y)) = g.wander_here() {
            g.mobs.retain(|m| (m.x - x).powi(2) + (m.y - y).powi(2) > 144.0);
            g.feats.wander_t = 999.0;
            g.debug_place_near(x + 4.0, y + 1.0, 1.0);
            idle(&mut g, 10);
            g.message = None;
            save(&mut g, scr, "churn_wander");
        }
        let (_, area, _) = crate::churnside::rolls(g.world_seed, g.quest.difficulty);
        g.debug_goto(LevelId::Area(6, area));
        quiet(&mut g);
        if let Some((x, y)) = g.mobs.iter().find(|m| m.boss && m.alive()).map(|m| (m.x, m.y)) {
            g.debug_place_near(x, y, 5.0);
            idle(&mut g, 60);
            g.message = None;
            save(&mut g, scr, "churn_echo");
        }
    }
    // Side content (side.rs): a shrine and its blessing, Skrat One-Ear and his gang, the Charnel Well, the
    // Well-Witch, a lore page and the journal on the map.
    {
        let mut g = Game::new(7, h);
        g.p.base_hp = 9999.0;
        g.p.recalc();
        g.p.hp = 9999.0;
        g.debug_goto(LevelId::Dungeon(0, 0));
        g.banner_t = 0.0;
        g.event_cd = 9999.0;
        if let Some((x, y)) = g.shrines.first().map(|s| s.at()) {
            g.mobs.retain(|m| (m.x - x).powi(2) + (m.y - y).powi(2) > 100.0);
            (g.p.x, g.p.y) = (x + 1.8, y - 1.0);
            idle(&mut g, 20);
            save(&mut g, scr, "side_shrine");
            (g.p.x, g.p.y) = (x + 0.9, y);
            idle(&mut g, 2);
            (g.p.x, g.p.y) = (x + 1.8, y - 1.0);
            idle(&mut g, 60);
            save(&mut g, scr, "side_blessed");
        }
        g.debug_goto(LevelId::Area(0, 8));
        g.banner_t = 0.0;
        g.event_cd = 9999.0;
        if let Some((x, y)) = g.mobs.iter().find(|m| m.superu == 1).map(|m| (m.x, m.y)) {
            g.debug_place_near(x, y, 4.5);
            idle(&mut g, 45);
            save(&mut g, scr, "side_skrat");
        }
        g.debug_goto(LevelId::Area(0, 1));
        g.banner_t = 0.0;
        g.event_cd = 9999.0;
        if let Some((x, y)) = g.portals.iter().find(|p| p.kind == crate::world::PortalKind::Entrance(crate::world::CHARNEL)).map(|p| (p.x, p.y)) {
            g.mobs.retain(|m| (m.x - x).powi(2) + (m.y - y).powi(2) > 100.0);
            (g.p.x, g.p.y) = (x + 1.5, y + 2.5);
            idle(&mut g, 20);
            save(&mut g, scr, "side_charnel");
        }
        g.debug_goto(LevelId::Dungeon(crate::world::CHARNEL, 1));
        g.banner_t = 0.0;
        g.event_cd = 9999.0;
        if let Some((x, y)) = g.mobs.iter().find(|m| m.boss).map(|m| (m.x, m.y)) {
            g.debug_place_near(x, y, 4.0);
            idle(&mut g, 70);
            save(&mut g, scr, "side_witch");
        }
        g.debug_goto(LevelId::Overworld);
        g.banner_t = 0.0;
        g.read_page(3);
        save(&mut g, scr, "side_page");
        g.dialog = None;
        g.p.pages |= 0b1011;
        g.p.supers |= 0b001;
        g.quest.side = [0; 32];
        g.quest.side[0] = 3;
        g.quest.side[1] = 1;
        g.message = None;
        g.show_map = true;
        idle(&mut g, 2);
        save(&mut g, scr, "side_journal");
    }
    // Act 6: Windward Anchorage, the Skyreach in a gust, the heralds of the sky and Solanthos.
    {
        let mut g = Game::new(7, h);
        g.quest.stage = 3;
        g.quest.stage2 = 3;
        g.quest.stage3 = 3;
        g.quest.stage4 = 3;
        g.quest.stage5 = 3;
        g.debug_goto(LevelId::Heavens);
        (g.p.x, g.p.y) = g.start;
        g.banner_t = 0.0;
        idle(&mut g, 60);
        save(&mut g, scr, "act6_town");
        g.debug_talk(Role::Seraphine);
        save(&mut g, scr, "act6_dialog");
        g.dialog = None;
        g.p.base_hp = 9999.0;
        g.p.recalc();
        g.p.hp = 9999.0;
        if let Some((x, y)) = g.bot_target().map(|t| (t.0, t.1)) {
            g.debug_place_near(x, y, 4.0);
            idle(&mut g, 40);
            save(&mut g, scr, "act6_wilds");
            g.wind_t = 0.0;
            g.wind_warn = 0.0;
            g.wind_gust = 2.0;
            idle(&mut g, 20);
            save(&mut g, scr, "act6_gust");
        }
        for (k, name) in [(20, "act6_vael"), (21, "act6_tempest"), (22, "act6_ophan"), (crate::world::ZENITH, "act6_solanthos")] {
            g.debug_goto(LevelId::Dungeon(k, crate::world::DUNGEONS[k].floors - 1));
            if let Some(i) = g.mobs.iter().position(|m| m.boss) {
                let (bx, by) = (g.mobs[i].x, g.mobs[i].y);
                g.debug_place_near(bx, by, 4.5);
                g.p.hp = 9999.0;
                if name == "act6_solanthos" {
                    g.mobs[i].hp = g.mobs[i].max_hp * 0.6;
                }
                idle(&mut g, 150);
                save(&mut g, scr, name);
            }
        }
    }
    // Act 5: Brinehollow, the Sunken Reach at low and high tide, the heralds and the Leviathan.
    {
        use crate::mobs::Kind;
        let mut g = Game::new(7, h);
        g.quest.stage = 3;
        g.quest.stage2 = 3;
        g.quest.stage3 = 3;
        g.quest.stage4 = 3;
        g.debug_goto(LevelId::Deep);
        (g.p.x, g.p.y) = g.start;
        g.banner_t = 0.0;
        idle(&mut g, 60);
        save(&mut g, scr, "act5_town");
        g.debug_talk(Role::Ysolde);
        save(&mut g, scr, "act5_dialog");
        g.dialog = None;
        g.p.base_hp = 9999.0;
        g.p.recalc();
        g.p.hp = 9999.0;
        if let Some((x, y)) = g.bot_target().map(|t| (t.0, t.1)) {
            g.debug_place_near(x, y, 4.0);
            idle(&mut g, 40);
            save(&mut g, scr, "act5_wilds");
            // High tide, on the edge of the flats.
            let (w, hh) = (g.d.w, g.d.h);
            let (px, py) = (g.p.x as i32, g.p.y as i32);
            let mut best: Option<(i32, i32, i32)> = None;
            for y in 2..hh - 2 {
                for x in 2..w - 2 {
                    let n = (-2..=2).flat_map(|dy| (-2..=2).map(move |dx| (dx, dy))).filter(|&(dx, dy)| g.d.ground_at(x + dx, y + dy) == 1).count();
                    if g.d.walkable(x, y) && g.d.ground_at(x, y) != 1 && n >= 10 {
                        let d = (x - px).pow(2) + (y - py).pow(2);
                        if best.map_or(true, |(bd, ..)| d < bd) {
                            best = Some((d, x, y));
                        }
                    }
                }
            }
            if let Some((_, x, y)) = best {
                (g.p.x, g.p.y) = (x as f32 + 0.5, y as f32 + 0.5);
            }
            g.tide_t = crate::tides::TIDE_CALM + crate::tides::TIDE_WARN + 6.0;
            idle(&mut g, 20);
            save(&mut g, scr, "act5_high_tide");
            g.tide_t = 0.0;
        }
        // Each herald and the Leviathan, a moment into the fight.
        for (k, name) in [(16, "act5_dregmoor"), (17, "act5_nacre"), (18, "act5_angler"), (crate::world::ABYSS, "act5_leviathan")] {
            g.debug_goto(LevelId::Dungeon(k, crate::world::DUNGEONS[k].floors - 1));
            if let Some(i) = g.mobs.iter().position(|m| m.boss) {
                let (bx, by) = (g.mobs[i].x, g.mobs[i].y);
                g.debug_place_near(bx, by, 4.5);
                g.p.hp = 9999.0;
                if name == "act5_leviathan" {
                    g.mobs[i].hp = g.mobs[i].max_hp * 0.5;
                }
                idle(&mut g, 150);
                save(&mut g, scr, name);
            }
        }
        let _ = Kind::Leviathan;
    }
    // Act 4: the Last Escapement, the Grinding Fields, and the Clockmaker's duel and engine.
    {
        let mut g = Game::new(7, h);
        g.quest.stage = 3;
        g.quest.stage2 = 3;
        g.quest.stage3 = 3;
        g.debug_goto(LevelId::Dominion);
        (g.p.x, g.p.y) = g.start;
        g.banner_t = 0.0;
        idle(&mut g, 60);
        save(&mut g, scr, "act4_town");
        g.debug_talk(Role::Tally);
        save(&mut g, scr, "act4_dialog");
        g.dialog = None;
        if let Some((x, y)) = g.bot_target().map(|t| (t.0, t.1)) {
            g.debug_place_near(x, y, 4.0);
            idle(&mut g, 40);
            save(&mut g, scr, "act4_wilds");
        }
        // Time mechanics: a struck stop-clock beside a law zone, foes crawling in its field.
        if !g.laws.is_empty() && !g.clocks.is_empty() {
            let (zx, zy) = (g.laws[0].x, g.laws[0].y);
            let spot = [(2.5f32, 1.0f32), (-2.5, 1.0), (1.0, 2.5), (1.0, -2.5)].into_iter().map(|(dx, dy)| (zx + dx, zy + dy)).find(|&(x, y)| !g.d.blocked(x, y, 0.6));
            if let Some((cx, cy)) = spot {
                (g.clocks[0].x, g.clocks[0].y) = (cx, cy);
                g.mobs.retain(|m| (m.x - zx).powi(2) + (m.y - zy).powi(2) > 400.0);
                for k in 0..4 {
                    let a = k as f32 * 1.6;
                    let (mx, my) = (zx + a.cos() * 2.0, zy + a.sin() * 2.0);
                    if !g.d.blocked(mx, my, 0.4) {
                        let m = crate::mobs::Mob::new(crate::mobs::Kind::Scarab, mx, my, 7.0, &mut g.rng);
                        g.mobs.push(m);
                    }
                }
                (g.p.x, g.p.y) = (cx, cy + 0.5);
                g.p.base_hp = 9999.0;
                g.p.recalc();
                g.p.hp = 9999.0;
                idle(&mut g, 2);
                // Step back so the clock shows.
                (g.p.x, g.p.y) = (cx + 1.5, cy + 1.5);
                idle(&mut g, 30);
                save(&mut g, scr, "act4_clock_law");
            }
        }
        // An ordinal squad marching in ranks behind its marshal, crows wheeling in.
        if let Some(mi) = g.mobs.iter().position(|m| m.kind == crate::mobs::Kind::Marshal && m.alive()) {
            let (mx, my) = (g.mobs[mi].x, g.mobs[mi].y);
            let spot = [(5.0f32, 0.0f32), (0.0, 5.0), (-5.0, 0.0), (0.0, -5.0), (4.0, 3.0)].into_iter().map(|(dx, dy)| (mx + dx, my + dy)).find(|&(x, y)| !g.d.blocked(x, y, 0.4));
            if let Some((x, y)) = spot {
                (g.p.x, g.p.y) = (x, y);
                g.clocks.clear();
                g.laws.clear();
                for k in 0..6 {
                    let (cx, cy) = (x + 3.0 + (k % 3) as f32 * 0.6, y - 2.0 + (k / 3) as f32 * 0.7);
                    if !g.d.blocked(cx, cy, 0.3) {
                        let c = crate::mobs::Mob::new(crate::mobs::Kind::ClockCrow, cx, cy, 7.0, &mut g.rng);
                        g.mobs.push(c);
                    }
                }
                for _ in 0..50 {
                    g.p.hp = g.p.max_hp;
                    g.update(&Input::default());
                    g.sfx.clear();
                }
                save(&mut g, scr, "act4_ordinals");
            }
        }
        let k = crate::world::HEART;
        g.debug_goto(LevelId::Dungeon(k, DUNGEONS[k].floors - 1));
        g.p.base_hp = 9999.0;
        g.p.recalc();
        g.p.hp = 9999.0;
        g.debug_near_boss();
        idle(&mut g, 20);
        if let Some(i) = g.mobs.iter().position(|m| m.kind == crate::mobs::Kind::Clockmaker) {
            g.mobs[i].special = 0.0;
            for _ in 0..12 {
                g.p.hp = 9999.0;
                g.update(&Input::default());
                g.sfx.clear();
            }
            save(&mut g, scr, "clockmaker_duel");
            g.mobs[i].hp = g.mobs[i].max_hp * 0.4;
            for _ in 0..90 {
                g.p.hp = 9999.0;
                g.update(&Input::default());
                g.sfx.clear();
            }
            save(&mut g, scr, "clockmaker_engine");
        }
    }
    // A waypoint in a dungeon, with the travel menu open.
    {
        let mut g = Game::new(7, h);
        g.waypoints.push(LevelId::Dungeon(0, 0));
        g.waypoints.push(LevelId::Dungeon(2, 1));
        g.debug_goto(LevelId::Dungeon(0, 1));
        g.banner_t = 0.0;
        let (wx, wy) = g.waypoint;
        g.p.x = wx + 1.3;
        g.p.y = wy + 0.4;
        idle(&mut g, 30);
        g.p.x = wx;
        g.p.y = wy;
        g.update(&Input::default());
        g.sfx.clear();
        idle(&mut g, 20);
        save(&mut g, scr, "waypoint");
        g.dialog = None;
    }
    // An elite pack: gold-named leader with minions, its name and modifiers on the bar.
    {
        let mut g = Game::new(7, h);
        g.debug_goto(LevelId::Dungeon(0, 1));
        g.p.max_hp = 9999.0;
        g.p.hp = 9999.0;
        let e = g.mobs.iter().position(|m| m.rank == crate::mobs::Rank::Elite);
        if let Some(i) = e {
            let (x, y) = (g.mobs[i].x, g.mobs[i].y);
            g.debug_place_near(x, y, 3.0);
            g.banner_t = 0.0;
            for _ in 0..40 {
                g.update(&Input::default());
                g.sfx.clear();
            }
            g.focus = Some(i);
            g.focus_t = 3.0;
            save(&mut g, scr, "elite");
        }
    }
    // Equipment: loot on the floor, then the inventory with gear worn and a full-ish bag.
    {
        use crate::items::{self, Rarity};
        let mut g = Game::new(11, h);
        g.debug_goto(LevelId::Dungeon(1, 0));
        idle(&mut g, 60);
        let (px, py) = (g.p.x, g.p.y);
        let mut rng = crate::rng::Rng::new(4);
        let loot = [Rarity::Normal, Rarity::Magic, Rarity::Rare, Rarity::Magic, Rarity::Unique];
        for (k, r) in loot.iter().enumerate() {
            let it = if *r == Rarity::Unique { items::unique(5) } else { items::roll(8, *r, &mut rng) };
            let a = k as f32 * 1.25;
            let (x, y) = (px + a.cos() * 1.6, py + a.sin() * 1.6);
            if !g.d.blocked(x, y, 0.2) {
                g.pickups.push(crate::game::Pickup { x, y, kind: crate::game::Drop::Item(Box::new(it)), t: 1.0, owner: crate::game::ANY });
            }
        }
        g.banner_t = 0.0;
        idle(&mut g, 2);
        save(&mut g, scr, "loot");
        g.pickups.retain(|k| !matches!(k.kind, crate::game::Drop::Item(_)));
        g.p.clvl = 14;
        for (w, r) in [(0, Rarity::Rare), (1, Rarity::Magic), (2, Rarity::Magic), (4, Rarity::Rare), (6, Rarity::Magic)] {
            let slot = items::WORN[w];
            let base = (0..items::BASES.len()).rev().find(|&b| items::BASES[b].slot == slot && items::BASES[b].lvl <= 10 && !items::BASES[b].unique_only).unwrap();
            g.p.gear.worn[w] = Some(items::roll_base(base, 10, r, &mut rng));
        }
        g.p.gear.worn[8] = Some(items::unique(5));
        for i in 0..14 {
            let r = [Rarity::Normal, Rarity::Magic, Rarity::Magic, Rarity::Rare][i % 4];
            g.p.gear.bag[i] = Some(items::roll(3 + i as u8, r, &mut rng));
        }
        g.p.gear.bag[14] = Some(items::unique(2));
        g.p.recalc();
        g.update(&Input { inv: true, ..Input::default() });
        if let Some(ui) = g.inv.as_mut() {
            ui.sel = crate::inventory::Cell::Bag(3);
        }
        save(&mut g, scr, "inventory");
        g.inv.as_mut().unwrap().sel = crate::inventory::Cell::Bag(14);
        save(&mut g, scr, "inventory_unique");
        // An item you're too low for: ENTER says why, on top of the bag.
        if let Some(it) = g.p.gear.bag[14].as_mut() {
            it.req = 60;
        }
        g.update(&Input { confirm: true, ..Input::default() });
        g.update(&Input::default());
        save(&mut g, scr, "inventory_refused");
        g.inv = None;
        // A road off the map (a wide gate with arrows), and an event's notice.
        g.debug_goto(LevelId::Area(0, 1));
        g.banner_t = 0.0;
        if let Some((x, y)) = g.portals.iter().find(|p| matches!(p.kind, crate::world::PortalKind::Exit(_))).map(|p| (p.x, p.y)) {
            g.mobs.retain(|m| (m.x - x).powi(2) + (m.y - y).powi(2) > 200.0);
            let (cx, cy) = (g.d.w as f32 / 2.0, g.d.h as f32 / 2.0);
            let (dx, dy) = (cx - x, cy - y);
            let l = (dx * dx + dy * dy).sqrt().max(0.01);
            g.debug_place_near(x + dx / l * 5.0, y + dy / l * 5.0, 1.0);
            g.portal_armed = false;
            g.notice("ambush", "AMBUSH!", "TWO PACKS ARE CLOSING IN. BACK INTO A NARROW SPOT SO THEY REACH YOU A FEW AT A TIME.");
            idle(&mut g, 20);
            g.message = None;
            save(&mut g, scr, "exit_gate");
        }
        // The how-to-play guide (its goals page), and the quit question.
        g.update(&Input { help: true, ..Input::default() });
        if let Some(d) = g.dialog.as_mut() {
            d.page = 5;
            d.refresh_options();
        }
        save(&mut g, scr, "guide");
        g.dialog = None;
        g.update(&Input { cancel: true, ..Input::default() });
        if let Some(d) = g.dialog.as_mut() {
            d.page = d.pages.len() - 1;
            d.refresh_options();
        }
        save(&mut g, scr, "quit_ask");
        g.dialog = None;
        // The help menu, a topic, and the gamepad buttons.
        g.open_help();
        save(&mut g, scr, "help_menu");
        g.open_topic(9);
        save(&mut g, scr, "help_topic");
        g.open_binds(0);
        save(&mut g, scr, "help_binds");
        // Large text (Options / Help): the help menu scrolls, a topic page, and a notice.
        crate::binds::set_large_text(true);
        g.open_help();
        if let Some(d) = g.dialog.as_mut() {
            d.sel = 8;
        }
        save(&mut g, scr, "help_large");
        g.open_topic(5);
        save(&mut g, scr, "help_large_topic");
        crate::binds::set_large_text(false);
        g.dialog = None;
        g.inv = None;
        // The stash, in town.
        g.debug_goto(LevelId::Overworld);
        (g.p.x, g.p.y) = g.start;
        for i in 0..7 {
            g.p.gear.stash[i] = Some(items::roll(6 + i as u8, [Rarity::Rare, Rarity::Magic][i % 2], &mut rng));
        }
        g.p.gear.stash[7] = Some(items::unique(3));
        g.open_inventory();
        g.inv.as_mut().unwrap().sel = crate::inventory::Cell::Stash(7);
        save(&mut g, scr, "stash");
        g.inv = None;
        // Trading with Gerta.
        g.p.gold = 900;
        g.restock();
        g.open_inventory();
        let ui = g.inv.as_mut().unwrap();
        ui.shop = true;
        ui.sel = crate::inventory::Cell::Shop(2);
        save(&mut g, scr, "shop_gear");
        g.inv = None;
        // Sets and gems: a set worn, socketed gear, loose gems, and the jeweler.
        let si = items::SETS.iter().position(|d| d.name == "EMBERWEAVE").unwrap();
        g.p.clvl = 20;
        g.p.gear = items::Gear::default();
        for (p, w) in [(0, 0), (1, 1), (2, 2)] {
            g.p.gear.worn[w] = Some(items::set_item(si, p));
        }
        let mut boots = items::roll_base(items::base_by_key("iboots").unwrap(), 10, Rarity::Normal, &mut rng);
        boots.sockets = 1;
        boots.gems = vec![items::Gem { kind: 3, grade: 4 }];
        g.p.gear.worn[4] = Some(boots);
        let mut staff = items::roll_base(items::base_by_key("ember").unwrap(), 16, Rarity::Normal, &mut rng);
        staff.sockets = 3;
        staff.gems = vec![items::Gem { kind: 0, grade: 5 }, items::Gem { kind: 6, grade: 3 }];
        g.p.gear.bag[0] = Some(staff);
        for k in 0..7u8 {
            g.p.gear.bag[2 + k as usize] = Some(items::gem_item(items::Gem { kind: k, grade: 1 + k % 5 }));
        }
        g.p.gear.bag[10] = Some(items::set_item(si, 3));
        g.p.gear.bag[11] = Some(items::set_item(3, 0));
        g.p.recalc();
        g.open_inventory();
        g.inv.as_mut().unwrap().sel = crate::inventory::Cell::Bag(10);
        save(&mut g, scr, "inventory_set");
        g.inv.as_mut().unwrap().sel = crate::inventory::Cell::Bag(0);
        save(&mut g, scr, "inventory_sockets");
        g.inv.as_mut().unwrap().sel = crate::inventory::Cell::Bag(2);
        g.inv.as_mut().unwrap().holding = Some(2);
        save(&mut g, scr, "inventory_gem");
        g.inv = None;
        g.debug_talk(crate::story::Role::Jeweler(0));
        save(&mut g, scr, "jeweler_talk");
        g.dialog = None;
        g.open_inventory();
        let ui = g.inv.as_mut().unwrap();
        ui.jewel = true;
        ui.sel = crate::inventory::Cell::Bag(0);
        save(&mut g, scr, "jeweler_bench");
        g.inv = None;
    }
    // Breakables: a cluster in each act's first dungeon, then one shattering.
    for (act, k) in [(0usize, 0usize), (1, 4), (2, 8), (3, 12)] {
        let mut g = Game::new(7, h);
        g.debug_goto(LevelId::Dungeon(k, 0));
        g.banner_t = 0.0;
        g.p.base_hp = 9999.0;
        g.p.recalc();
        g.p.hp = 9999.0;
        g.mobs.retain(|m| crate::breakables::is_prop(m.kind));
        let Some(i) = (0..g.mobs.len()).min_by(|&a, &b| {
            let da = (g.mobs[a].x - g.start.0).powi(2) + (g.mobs[a].y - g.start.1).powi(2);
            let db = (g.mobs[b].x - g.start.0).powi(2) + (g.mobs[b].y - g.start.1).powi(2);
            da.total_cmp(&db)
        }) else {
            continue;
        };
        let (x, y) = (g.mobs[i].x, g.mobs[i].y);
        g.debug_place_near(x, y, 2.0);
        idle(&mut g, 4);
        save(&mut g, scr, &format!("breakables_act{}", act + 1));
        if act == 0 {
            g.hit_mob(i, 50.0, 0.0, 0.0, None, false);
            idle(&mut g, 4);
            save(&mut g, scr, "breakables_shatter");
        }
    }
    // HUD details: out of mana (EMBER), hungry, low stamina, food on the floor.
    let mut g = Game::new(7, h);
    g.debug_goto(LevelId::Dungeon(0, 0));
    idle(&mut g, 200);
    g.p.mana = 2.0;
    g.p.food = 18.0;
    g.p.stamina = 40.0;
    g.debug_food_nearby();
    save(&mut g, scr, "hud");
}
