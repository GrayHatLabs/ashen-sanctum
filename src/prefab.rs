//! Prefab pieces (docs/PREFABS_PLAN.md): small hand-made maps that the generator stamps into the random
//! dungeons, the Diablo 2 way. The layout stays random; what fills a room is hand-designed.
//!
//! A prefab fills the middle of a room and leaves the room's outer ring of floor alone. Every corridor
//! joins a room at its edge, so the ring links them all and a prefab can never seal a way off (the
//! plan's "connectors": for rooms, the ring is the connector). Its own open ground must reach its edge,
//! which loading checks.
//!
//! Files: `prefabs/*.json`, embedded at build time (build.rs); a `prefabs/` folder where the game runs
//! (`$ASHEN_PREFABS` overrides it) adds to them or replaces one of the same name. The format:
//!
//! ```json
//! { "version": 1, "name": "ossuary", "themes": ["crypt", "catacombs"], "weight": 1.0, "max": 2,
//!   "turn": true, "tiles": ["d.d.d", ".....", "d.p.d"], "props": [] }
//! ```
//!
//! Tiles, one string per row (2 to 16 wide and high):
//! - `.` floor, `#` wall, `~` water, `%` lava, `d` the act's own scenery (a gravestone, an ice crystal,
//!   a cog pile...), `o` covered by one of `props` (by art name, e.g. `gravestone`, with x, y, w, h).
//! - Markers, rolled when the map is built, on floor: `p` a monster pack (the dungeon's own kinds),
//!   `c` a champion pack, `e` an elite and its minions, `s` a shrine, `b` breakables, `g` a loot pile.
//!
//! `themes` (empty: any dungeon) says where it may appear, `weight` how often against the others, `max`
//! how many on one floor, `turn` whether it may be turned and mirrored (eight ways from one design).
use crate::dungeon::{Room, Tile, LAVA, WATER};
use crate::mobs::{Kind, Mob};
use crate::rng::Rng;
use crate::world::{Level, Prop, PropKind, Theme};
use std::sync::OnceLock;

include!(concat!(env!("OUT_DIR"), "/prefabs_gen.rs"));

/// The biggest prefab side (rooms are 6-12 tiles: 4-10 inside the ring; larger ones wait for phase 3).
pub const MAX_SIDE: i32 = 16;

pub struct Prefab {
    pub name: String,
    /// Where it may appear (empty: any dungeon).
    pub themes: Vec<Theme>,
    pub weight: f32,
    pub max: u32,
    pub turn: bool,
    pub w: i32,
    pub h: i32,
    /// One byte per cell, row by row: the tile characters above.
    pub cells: Vec<u8>,
    /// Named props: kind, x, y, w, h (in the prefab's own cells).
    pub props: Vec<(PropKind, i32, i32, i32, i32)>,
}

#[derive(serde::Deserialize)]
struct PrefabFile {
    version: u32,
    name: String,
    #[serde(default)]
    themes: Vec<String>,
    #[serde(default = "one")]
    weight: f32,
    #[serde(default = "two")]
    max: u32,
    #[serde(default = "yes")]
    turn: bool,
    tiles: Vec<String>,
    #[serde(default)]
    props: Vec<PropEnt>,
}

#[derive(serde::Deserialize)]
struct PropEnt {
    kind: String,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
}

fn one() -> f32 {
    1.0
}
fn two() -> u32 {
    2
}
fn yes() -> bool {
    true
}

const CHARS: &[u8] = b".#~%dopcesbg";

/// Open ground: you can walk on it (markers stand on floor).
fn open(c: u8) -> bool {
    matches!(c, b'.' | b'p' | b'c' | b'e' | b'b' | b'g')
}

/// Reads and checks one prefab file.
pub fn parse(text: &str) -> Result<Prefab, String> {
    let f: PrefabFile = serde_json::from_str(text).map_err(|e| e.to_string())?;
    if f.version != 1 {
        return Err(format!("version {} (this game reads 1)", f.version));
    }
    let name = f.name.trim().to_string();
    // Names are also file names (the editor saves `<name>.json`, snapshots write `prefab_<name>.bmp`).
    if name.is_empty() || name.len() > 40 || !name.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_' || c == b'-') {
        return Err("a name of 1-40 letters, digits, _ or -".into());
    }
    let h = f.tiles.len() as i32;
    let w = f.tiles.first().map_or(0, |r| r.len()) as i32;
    if !(2..=MAX_SIDE).contains(&w) || !(2..=MAX_SIDE).contains(&h) {
        return Err(format!("{w}x{h}: each side must be 2-{MAX_SIDE}"));
    }
    if f.tiles.iter().any(|r| r.len() as i32 != w) {
        return Err("rows of different lengths".into());
    }
    let cells: Vec<u8> = f.tiles.iter().flat_map(|r| r.bytes()).collect();
    if let Some(c) = cells.iter().find(|c| !CHARS.contains(c)) {
        return Err(format!("unknown tile {:?}", *c as char));
    }
    let mut themes = vec![];
    for t in &f.themes {
        themes.push(crate::levels::theme_named(t).ok_or_else(|| format!("unknown theme {t:?}"))?);
    }
    if !(f.weight > 0.0 && f.weight <= 100.0) {
        return Err("weight must be above 0 (up to 100)".into());
    }
    // Props: known, inside, on their own `o` cells; and every `o` is under one.
    let mut covered = vec![false; cells.len()];
    let mut props = vec![];
    for p in &f.props {
        let kind = crate::levels::prop_named(&p.kind).ok_or_else(|| format!("unknown prop {:?}", p.kind))?;
        if p.w < 1 || p.h < 1 || p.x < 0 || p.y < 0 || p.x + p.w > w || p.y + p.h > h {
            return Err(format!("prop {:?} is outside the prefab", p.kind));
        }
        for y in p.y..p.y + p.h {
            for x in p.x..p.x + p.w {
                let i = (y * w + x) as usize;
                if cells[i] != b'o' || covered[i] {
                    return Err(format!("prop {:?} must stand on its own 'o' cells", p.kind));
                }
                covered[i] = true;
            }
        }
        props.push((kind, p.x, p.y, p.w, p.h));
    }
    if cells.iter().zip(&covered).any(|(&c, &k)| c == b'o' && !k) {
        return Err("an 'o' cell with no prop on it".into());
    }
    if !cells.iter().any(|&c| open(c)) {
        return Err("no open ground".into());
    }
    // Every bit of open ground reaches the edge (the room's ring of floor is all round it).
    let mut seen = vec![false; cells.len()];
    let mut todo: Vec<(i32, i32)> = vec![];
    for y in 0..h {
        for x in 0..w {
            if (x == 0 || y == 0 || x == w - 1 || y == h - 1) && open(cells[(y * w + x) as usize]) {
                seen[(y * w + x) as usize] = true;
                todo.push((x, y));
            }
        }
    }
    while let Some((x, y)) = todo.pop() {
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let (nx, ny) = (x + dx, y + dy);
            if nx >= 0 && ny >= 0 && nx < w && ny < h {
                let i = (ny * w + nx) as usize;
                if !seen[i] && open(cells[i]) {
                    seen[i] = true;
                    todo.push((nx, ny));
                }
            }
        }
    }
    if let Some(i) = (0..cells.len()).find(|&i| open(cells[i]) && !seen[i]) {
        return Err(format!("open ground at {},{} can't be reached from the edge", i as i32 % w, i as i32 / w));
    }
    Ok(Prefab { name, themes, weight: f.weight, max: f.max.max(1), turn: f.turn, w, h, cells, props })
}

static FORCED: OnceLock<String> = OnceLock::new();

/// `--prefab <name>` (testing one in the game): every dungeon room it fits gets it, whatever the theme or
/// its `max`. Refuses a name that isn't loaded, listing the ones that are.
pub fn force(name: &str) -> Result<(), String> {
    if !all().iter().any(|p| p.name == name) {
        let names: Vec<&str> = all().iter().map(|p| p.name.as_str()).collect();
        return Err(format!("no prefab named {name:?} (loaded: {})", names.join(", ")));
    }
    let _ = FORCED.set(name.to_string());
    Ok(())
}

/// The prefab being tested with `--prefab`, if any.
pub fn forced() -> Option<&'static str> {
    FORCED.get().map(String::as_str)
}

/// Where prefab files on disk are read from.
pub fn dir() -> std::path::PathBuf {
    std::env::var_os("ASHEN_PREFABS").map(Into::into).unwrap_or_else(|| "prefabs".into())
}

/// Every prefab: the built-in ones, then the disk folder's (one of the same name replaces it). Loaded once.
pub fn all() -> &'static [Prefab] {
    static ALL: OnceLock<Vec<Prefab>> = OnceLock::new();
    ALL.get_or_init(|| {
        let mut list: Vec<Prefab> = vec![];
        let add = |from: &str, text: &str, list: &mut Vec<Prefab>| match parse(text) {
            Ok(p) => {
                list.retain(|q| q.name != p.name);
                list.push(p);
            }
            Err(e) => eprintln!("prefab {from}: {e}"),
        };
        for (name, text) in EMBEDDED_PREFABS {
            add(name, text, &mut list);
        }
        if !cfg!(test) {
            if let Ok(rd) = std::fs::read_dir(dir()) {
                let mut files: Vec<_> = rd.filter_map(|e| e.ok()).map(|e| e.path()).filter(|p| p.extension().map_or(false, |x| x == "json")).collect();
                files.sort();
                for p in files {
                    // Small files only: a prefab is a few hundred bytes.
                    match std::fs::metadata(&p) {
                        Ok(m) if m.len() <= 64 * 1024 => {}
                        _ => continue,
                    }
                    if let Ok(text) = std::fs::read_to_string(&p) {
                        add(&p.display().to_string(), &text, &mut list);
                    }
                }
            }
        }
        list
    })
}

impl Prefab {
    /// Its size turned one of eight ways (0-3 quarter turns, 4-7 mirrored first).
    pub fn dims(&self, o: u8) -> (i32, i32) {
        if o % 2 == 1 {
            (self.h, self.w)
        } else {
            (self.w, self.h)
        }
    }

    /// Where its cell (x, y) lands, turned `o` ways.
    pub fn turn(&self, o: u8, x: i32, y: i32) -> (i32, i32) {
        let (w, h) = (self.w, self.h);
        let x = if o >= 4 { w - 1 - x } else { x };
        match o % 4 {
            0 => (x, y),
            1 => (h - 1 - y, x),
            2 => (w - 1 - x, h - 1 - y),
            _ => (y, w - 1 - x),
        }
    }

    /// The ways it may be turned.
    fn ways(&self) -> &'static [u8] {
        if self.turn {
            &[0, 1, 2, 3, 4, 5, 6, 7]
        } else {
            &[0]
        }
    }

    fn suits(&self, theme: Theme) -> bool {
        self.themes.is_empty() || self.themes.contains(&theme)
    }
}

/// A prefab for a room (and which way to turn it), or none: the ones that suit the theme, fit inside the
/// room's ring and aren't used up on this floor (`used`: how many of each by name), by weight.
pub fn pick(theme: Theme, r: &Room, used: &[(String, u32)], rng: &mut Rng) -> Option<(&'static Prefab, u8)> {
    let (iw, ih) = (r.w - 2, r.h - 2);
    let mut fits: Vec<(&'static Prefab, Vec<u8>)> = vec![];
    for p in all() {
        let n = used.iter().find(|u| u.0 == p.name).map_or(0, |u| u.1);
        match forced() {
            Some(f) if p.name != f => continue,
            Some(_) => {}
            None if !p.suits(theme) || n >= p.max => continue,
            None => {}
        }
        let ways: Vec<u8> = p.ways().iter().copied().filter(|&o| {
            let (w, h) = p.dims(o);
            w <= iw && h <= ih
        }).collect();
        if !ways.is_empty() {
            fits.push((p, ways));
        }
    }
    let total: f32 = fits.iter().map(|f| f.0.weight).sum();
    if total <= 0.0 {
        return None;
    }
    let mut roll = rng.f() * total;
    for (p, ways) in fits {
        roll -= p.weight;
        if roll <= 0.0 {
            return Some((p, ways[rng.range(0, ways.len() as i32) as usize]));
        }
    }
    None
}

/// The act's own one-tile scenery, for `d` cells.
fn decor(act: usize, rng: &mut Rng) -> PropKind {
    let kinds = decor_kinds(act);
    kinds[rng.range(0, kinds.len() as i32) as usize]
}

/// Which scenery each act's `d` cells may become (the level editor's catalog shows them too).
pub fn decor_kinds(act: usize) -> &'static [PropKind] {
    match act {
        0 => &[PropKind::Rock, PropKind::Gravestone],
        1 => &[PropKind::IceCrystal, PropKind::SnowRock],
        2 => &[PropKind::Gravestone, PropKind::GlowShrooms],
        3 => &[PropKind::CogPile, PropKind::SteamVent, PropKind::GasLamp],
        4 => &[PropKind::Coral1, PropKind::Coral2, PropKind::Kelp],
        5 => &[PropKind::AngelStatue, PropKind::SkyLamp, PropKind::MarbleRuin],
        _ => &[PropKind::GlowShrooms, PropKind::Rock],
    }
}

/// What a floor holds, for the markers: its act, its monsters, its difficulty and how deep it is.
pub struct Fill<'a> {
    pub act: usize,
    pub monsters: &'a [Kind],
    pub tier: f32,
    pub floor: usize,
}

/// Stamps a prefab into a room (turned `o` ways, centred inside the ring) and rolls its markers. The room is
/// remembered on the level, so later passes (pools, breakables) leave it as designed.
pub fn stamp(lv: &mut Level, r: Room, p: &Prefab, o: u8, fill: &Fill, rng: &mut Rng) {
    let (dw, dh) = p.dims(o);
    let (ox, oy) = (r.x + 1 + (r.w - 2 - dw) / 2, r.y + 1 + (r.h - 2 - dh) / 2);
    // The middle starts clear (no pillars): the prefab says what stands there.
    for y in r.y + 1..r.y + r.h - 1 {
        for x in r.x + 1..r.x + r.w - 1 {
            lv.d.set(x, y, Tile::Floor);
        }
    }
    let mut marks: Vec<(u8, f32, f32)> = vec![];
    for sy in 0..p.h {
        for sx in 0..p.w {
            let (tx, ty) = p.turn(o, sx, sy);
            let (x, y) = (ox + tx, oy + ty);
            match p.cells[(sy * p.w + sx) as usize] {
                b'#' => lv.d.set(x, y, Tile::Wall),
                b'~' => lv.d.set_liquid(x, y, WATER),
                b'%' => lv.d.set_liquid(x, y, LAVA),
                b'o' => lv.d.set(x, y, Tile::Prop),
                b'd' => {
                    lv.d.set(x, y, Tile::Prop);
                    let k = decor(fill.act, rng);
                    lv.props.push(Prop::on(k, x, y, 1, 1));
                }
                b's' => {
                    lv.d.set(x, y, Tile::Prop);
                    lv.props.push(Prop::on(PropKind::Shrine(fill.act as u8), x, y, 1, 1));
                    let kind = crate::side::BLESSINGS[rng.range(0, crate::side::BLESSINGS.len() as i32) as usize];
                    lv.shrines.push(crate::side::Shrine { x, y, kind, used: false });
                }
                c @ (b'p' | b'c' | b'e' | b'b' | b'g') => marks.push((c, x as f32 + 0.5, y as f32 + 0.5)),
                _ => {}
            }
        }
    }
    for &(kind, px, py, pw, ph) in &p.props {
        // The footprint turned with the rest: its two far corners, turned, bound it.
        let (ax, ay) = p.turn(o, px, py);
        let (bx, by) = p.turn(o, px + pw - 1, py + ph - 1);
        let (x0, y0) = (ox + ax.min(bx), oy + ay.min(by));
        let (fw, fh) = ((ax - bx).abs() + 1, (ay - by).abs() + 1);
        lv.props.push(Prop::on(kind, x0, y0, fw, fh));
    }
    for (c, x, y) in marks {
        match c {
            b'p' => {
                let n = rng.range(3, 5) + fill.floor as i32;
                pack(lv, fill, x, y, n, rng);
            }
            // Champions and elites are made when the level is played (`promote`, with the game's other elites),
            // so the generated map itself (and a level file saved from it) holds plain monsters.
            b'c' => {
                pack(lv, fill, x, y, 3, rng);
                lv.prefab_ranks.push((x, y, false));
            }
            b'e' => {
                pack(lv, fill, x, y, 4, rng);
                lv.prefab_ranks.push((x, y, true));
            }
            b'b' => {
                let n = rng.range(2, 5);
                for k in 0..n {
                    let a = k as f32 / n as f32 * std::f32::consts::TAU + rng.rf(-0.3, 0.3);
                    let (bx, by) = if k == 0 { (x, y) } else { (x + a.cos() * 0.9, y + a.sin() * 0.9) };
                    if !lv.d.blocked(bx, by, 0.34) {
                        crate::breakables::spawn(lv, bx, by, fill.act as u8, rng);
                    }
                }
            }
            _ => {
                // A loot pile: gold, and maybe a potion.
                for k in 0..rng.range(2, 4) {
                    let a = k as f32 * 2.1 + rng.rf(0.0, 0.6);
                    let amount = rng.range(6, 16) * (1 + fill.tier as i32);
                    lv.pickups.push(crate::game::Pickup { x: x + a.cos() * 0.4, y: y + a.sin() * 0.4, kind: crate::game::Drop::Gold(amount), t: 1.0, owner: crate::game::ANY });
                }
                if rng.chance(0.4) {
                    let kind = if rng.chance(0.5) { crate::game::Drop::Health } else { crate::game::Drop::Mana };
                    lv.pickups.push(crate::game::Pickup { x, y: y + 0.3, kind, t: 1.0, owner: crate::game::ANY });
                }
            }
        }
    }
    lv.prefab_rooms.push(r);
}

/// Makes the prefabs' champion packs and elites (build_for, before the level's random ones): the plain monsters
/// nearest each marker are promoted, as add_elites does it.
pub fn promote(lv: &mut Level, seed: u64) {
    use crate::mobs::Rank;
    let mut rng = Rng::new(seed ^ 0x7e1f_0c4a_93d1);
    for (x, y, elite) in std::mem::take(&mut lv.prefab_ranks) {
        let mut near: Vec<(usize, f32)> = (0..lv.mobs.len())
            .filter(|&i| !lv.mobs[i].boss && lv.mobs[i].rank == Rank::Normal && !crate::breakables::is_prop(lv.mobs[i].kind))
            .map(|i| (i, (lv.mobs[i].x - x).powi(2) + (lv.mobs[i].y - y).powi(2)))
            .filter(|n| n.1 < 9.0)
            .collect();
        near.sort_by(|a, b| a.1.total_cmp(&b.1));
        if elite {
            let mods = crate::mobs::roll_mods(2, &mut rng);
            let shared = crate::mobs::MODS.iter().map(|m| m.0).find(|m| mods & m != 0).unwrap_or(0);
            let name = crate::mobs::elite_name(&mut rng);
            for (k, &(i, _)) in near.iter().take(4).enumerate() {
                if k == 0 {
                    lv.mobs[i].promote(Rank::Elite, mods, Some(name.clone()));
                } else {
                    lv.mobs[i].promote(Rank::Minion, shared, None);
                }
            }
        } else {
            let mods = crate::mobs::roll_mods(1, &mut rng);
            for &(i, _) in near.iter().take(3) {
                lv.mobs[i].promote(Rank::Champion, mods, None);
            }
        }
    }
}

/// A pack of the floor's monsters around (x, y): mostly one kind.
fn pack(lv: &mut Level, fill: &Fill, x: f32, y: f32, n: i32, rng: &mut Rng) {
    if fill.monsters.is_empty() {
        return;
    }
    let main = fill.monsters[rng.range(0, fill.monsters.len() as i32) as usize];
    let mut made = 0;
    for t in 0..n * 12 {
        if made >= n {
            break;
        }
        let spread = 0.4 + t as f32 * 0.05;
        let (mx, my) = if made == 0 && t == 0 { (x, y) } else { (x + rng.rf(-spread, spread).min(2.0), y + rng.rf(-spread, spread).min(2.0)) };
        if lv.d.blocked(mx, my, 0.35) || lv.mobs.iter().any(|m| (m.x - mx).abs() + (m.y - my).abs() < 0.8) {
            continue;
        }
        let kind = if rng.chance(0.25) { fill.monsters[rng.range(0, fill.monsters.len() as i32) as usize] } else { main };
        lv.mobs.push(Mob::new(kind, mx, my, fill.tier, rng));
        made += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_built_in_prefab_loads_and_keeps_its_room_open_every_way_round() {
        assert!(all().len() >= 6, "the starter prefabs");
        for (name, text) in EMBEDDED_PREFABS {
            parse(text).unwrap_or_else(|e| panic!("{name}: {e}"));
        }
        let mut rng = Rng::new(3);
        for p in all() {
            for &o in p.ways() {
                let (dw, dh) = p.dims(o);
                // The smallest room it fits: the prefab plus the ring, inside a walled map.
                let r = Room { x: 4, y: 4, w: dw + 2, h: dh + 2 };
                let mut d = crate::dungeon::Dungeon::blank(dw + 10, dh + 10, Tile::Wall);
                for y in r.y..r.y + r.h {
                    for x in r.x..r.x + r.w {
                        d.set(x, y, Tile::Floor);
                    }
                }
                let mut lv = crate::world::empty_level(crate::world::LevelId::Dungeon(0, 0), "TEST".into(), Theme::Crypt, 1.0, d);
                lv.start = (r.x as f32 + 0.5, r.y as f32 + 0.5);
                let fill = Fill { act: 0, monsters: crate::world::DUNGEONS[0].monsters, tier: 1.0, floor: 0 };
                stamp(&mut lv, r, p, o, &fill, &mut rng);
                let seen = crate::world::reachable(&lv);
                let at = |x: f32, y: f32| seen[(y as i32 * lv.d.w + x as i32) as usize];
                // The whole ring stays open, and so does every open cell.
                for y in r.y..r.y + r.h {
                    for x in r.x..r.x + r.w {
                        let ring = x == r.x || y == r.y || x == r.x + r.w - 1 || y == r.y + r.h - 1;
                        if ring || lv.d.walkable(x, y) {
                            assert!(seen[(y * lv.d.w + x) as usize], "{} way {o}: {x},{y} cut off", p.name);
                        }
                    }
                }
                for m in &lv.mobs {
                    assert!(at(m.x, m.y), "{} way {o}: a monster in a wall", p.name);
                }
                for k in &lv.pickups {
                    assert!(at(k.x, k.y), "{} way {o}: loot out of reach", p.name);
                }
                // Props sit on blocked cells inside the room.
                for pr in &lv.props {
                    let (x0, y0, fw, fh) = pr.foot;
                    assert!(x0 > r.x && y0 > r.y && x0 + fw < r.x + r.w && y0 + fh < r.y + r.h, "{} way {o}: a prop on the ring", p.name);
                }
            }
        }
    }

    #[test]
    fn a_file_saved_by_the_editor_loads() {
        // The shape tools/level-editor/prefab.html writes: a prop on its 'o' cell, every marker.
        let text = r######"{
  "version": 1, "name": "editor_room", "themes": ["crypt", "catacombs"], "weight": 1.5, "max": 1, "turn": false,
  "tiles": ["#####", "#.e.#", "##.##", "pcgbs", ".o.d."],
  "props": [{ "kind": "rock1", "x": 1, "y": 4, "w": 1, "h": 1 }]
}"######;
        let p = parse(text).expect("editor file loads");
        assert_eq!((p.w, p.h, p.max, p.turn, p.props.len(), p.themes.len()), (5, 5, 1, false, 1, 2));
        for name in ["../up", "a b", "dot.name", ""] {
            assert!(parse(&text.replace("editor_room", name)).is_err(), "{name:?} should be refused");
        }
    }

    #[test]
    fn bad_prefabs_are_refused() {
        let base = |tiles: &str, props: &str| format!(r#"{{"version":1,"name":"t","tiles":{tiles},"props":{props}}}"#);
        assert!(parse(&base(r#"["...","...","..."]"#, "[]")).is_ok());
        assert!(parse(&base(r#"["...",".."]"#, "[]")).is_err(), "ragged rows");
        assert!(parse(&base(r#"["..x","...","..."]"#, "[]")).is_err(), "unknown tile");
        assert!(parse(&base(r####"["###","#.#","###"]"####, "[]")).is_err(), "sealed-off floor");
        assert!(parse(&base(r#"["...",".o.","..."]"#, "[]")).is_err(), "an 'o' with no prop");
        assert!(parse(&base(r#"["...",".o.","..."]"#, r#"[{"kind":"gravestone","x":1,"y":1,"w":1,"h":1}]"#)).is_ok());
        assert!(parse(&base(r#"["...",".o.","..."]"#, r#"[{"kind":"no_such","x":1,"y":1,"w":1,"h":1}]"#)).is_err(), "unknown prop");
        assert!(parse(&base(r#"["...",".o.","..."]"#, r#"[{"kind":"gravestone","x":2,"y":2,"w":2,"h":1}]"#)).is_err(), "a prop outside");
        assert!(parse(&base(&format!("[{}]", vec!["\".\""; 17].join(",")), "[]")).is_err(), "too tall");
        assert!(parse(r#"{"version":2,"name":"t","tiles":["..",".."]}"#).is_err(), "a newer format");
    }

    #[test]
    fn turning_keeps_every_cell_inside() {
        let p = parse(r#"{"version":1,"name":"t","tiles":["....","..##","...."]}"#).unwrap();
        for o in 0..8 {
            let (w, h) = p.dims(o);
            let mut hit = vec![false; (w * h) as usize];
            for y in 0..p.h {
                for x in 0..p.w {
                    let (tx, ty) = p.turn(o, x, y);
                    assert!(tx >= 0 && ty >= 0 && tx < w && ty < h);
                    assert!(!hit[(ty * w + tx) as usize], "two cells in one place");
                    hit[(ty * w + tx) as usize] = true;
                }
            }
        }
    }
}
