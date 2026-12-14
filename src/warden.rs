//! The Storm Warden, the ninth playable class (docs/WARDEN_CLASS.md): a longbow ranger of the storm-lashed
//! moors, the first archer. She runs on **Focus** (`p.mana`): it fills while she stands her ground and
//! slips away while she moves in a fight, so she plays plant-and-loose, then step away. Standing still for a
//! moment makes her **Steady**: harder arrows that pierce one more foe. Her storm arrows chain lightning, her
//! traps thunder, her hawk hunts what she shoots, and the sky answers her (Stormcaller, Tempest).
//!
//! Gems set in her weapon tip her arrows (fletching): ruby burns, sapphire chills, topaz calls lightning,
//! emerald pierces, amethyst knocks back, diamond strikes true (crits), skull drinks life.
use crate::game::{move_circle, Game, Light, PKind, Particle, Sfx, DT, PLAYER_R};
use crate::gfx::{rgb, Screen};
use crate::skills::{Skill, Skills, MAX_RANK};

pub fn is_warden(s: Skill) -> bool {
    crate::skills::WARDEN.contains(&s)
}

fn up(r: u8) -> f32 {
    (r.max(1) - 1) as f32
}

// ------------------------------------------------------------------ Focus and Steady

/// Focus regained per second while she stands still (Stillness adds to it).
pub const FOCUS_STILL: f32 = 11.0;
/// Focus lost per second while she moves in a fight (out of a fight it trickles back even on the move).
pub const FOCUS_MOVE: f32 = 3.0;
pub const FOCUS_CALM: f32 = 3.0;
/// Focus back for each Longbow Shot that lands.
pub const FOCUS_HIT: f32 = 2.0;
/// Standing still this long makes her Steady.
pub const STEADY_TIME: f32 = 0.5;
/// Steady: this much more damage (Stillness adds), and one more foe pierced.
pub const STEADY_BONUS: f32 = 0.2;

// ------------------------------------------------------------------ numbers per rank

pub const ARROW_SPEED: f32 = 17.0;
pub const ARROW_RANGE: f32 = 12.0;
/// Seconds to draw and loose (before cast speed).
pub const DRAW_TIME: f32 = 0.42;
pub fn shot_dmg(r: u8) -> (f32, f32) {
    let k = 1.0 + 0.16 * up(r);
    (8.0 * k, 13.0 * k)
}
pub fn volley_count(r: u8) -> usize {
    (3 + r.max(1) as usize / 2).min(8)
}
pub fn volley_dmg(r: u8) -> (f32, f32) {
    let k = 1.0 + 0.14 * up(r);
    (6.0 * k, 10.0 * k)
}
pub fn volley_cost(r: u8) -> f32 {
    10.0 + 0.3 * up(r)
}
pub fn still_bonus(r: u8) -> f32 {
    0.03 * r as f32
}
pub fn still_regen(r: u8) -> f32 {
    0.1 * r as f32
}
pub fn storm_dmg(r: u8) -> (f32, f32) {
    let k = 1.0 + 0.15 * up(r);
    (10.0 * k, 16.0 * k)
}
pub fn storm_chains(r: u8) -> usize {
    2 + r.max(1) as usize / 3
}
pub const CHAIN_RANGE: f32 = 4.0;
pub fn storm_cost(r: u8) -> f32 {
    9.0 + 0.3 * up(r)
}
pub fn trap_dmg(r: u8) -> f32 {
    18.0 + 6.0 * up(r)
}
pub const TRAP_RANGE: f32 = 8.0;
pub const TRAP_ARM: f32 = 0.5;
pub const TRAP_TRIGGER: f32 = 1.2;
pub const TRAP_RADIUS: f32 = 2.2;
pub const TRAP_LIFE: f32 = 20.0;
pub const TRAP_MAX: usize = 3;
pub fn trap_cost(r: u8) -> f32 {
    14.0 + 0.3 * up(r)
}
pub fn hawk_time(r: u8) -> f32 {
    45.0 + 5.0 * up(r)
}
pub fn hawk_dmg(r: u8) -> f32 {
    6.0 + 2.5 * up(r)
}
/// A foe the hawk marked takes this much more from her arrows.
pub fn hunt_bonus(r: u8) -> f32 {
    0.15 + 0.01 * up(r)
}
pub const HUNT_TIME: f32 = 4.0;
pub const HAWK_DIVE_CD: f32 = 1.4;
pub const HAWK_RANGE: f32 = 8.0;
pub const HAWK_COST: f32 = 20.0;
pub fn pin_dmg(r: u8) -> (f32, f32) {
    let k = 1.0 + 0.15 * up(r);
    (16.0 * k, 24.0 * k)
}
pub fn pin_time(r: u8) -> f32 {
    1.2 + 0.1 * up(r)
}
pub fn pin_cost(r: u8) -> f32 {
    16.0 + 0.4 * up(r)
}
pub const GALE_DIST: f32 = 4.5;
pub fn gale_cd(r: u8) -> f32 {
    (3.0 - 0.1 * up(r)).max(1.5)
}
pub const GALE_COST: f32 = 8.0;
pub fn caller_chance(r: u8) -> f32 {
    if r == 0 {
        0.0
    } else {
        (0.08 + 0.015 * up(r)).min(0.25)
    }
}
pub fn bolt_dmg(r: u8) -> f32 {
    14.0 + 5.0 * up(r)
}
pub const BOLT_RADIUS: f32 = 1.2;
pub fn rain_dmg(r: u8) -> f32 {
    5.0 + 1.6 * up(r)
}
pub const RAIN_RADIUS: f32 = 2.6;
pub const RAIN_RANGE: f32 = 10.0;
pub const RAIN_TIME: f32 = 2.5;
pub fn rain_cost(r: u8) -> f32 {
    30.0 + 0.6 * up(r)
}
pub fn tempest_time(r: u8) -> f32 {
    8.0 + 0.3 * r as f32
}
pub fn tempest_dmg(r: u8) -> f32 {
    16.0 + 5.0 * up(r)
}
pub const TEMPEST_RADIUS: f32 = 7.0;
pub const TEMPEST_CD: f32 = 30.0;
pub fn tempest_cost(r: u8) -> f32 {
    45.0 + 1.0 * up(r)
}

pub fn mana_cost(s: Skill, r: u8) -> f32 {
    match s {
        Skill::Volley => volley_cost(r),
        Skill::StormArrow => storm_cost(r),
        Skill::ThunderTrap => trap_cost(r),
        Skill::StormHawk => HAWK_COST,
        Skill::PinningShot => pin_cost(r),
        Skill::GaleStep => GALE_COST,
        Skill::ArrowRain => rain_cost(r),
        Skill::Tempest => tempest_cost(r),
        _ => 0.0,
    }
}

pub fn cooldown_of(s: Skill) -> f32 {
    match s {
        Skill::GaleStep => 3.0,
        Skill::Tempest => TEMPEST_CD,
        _ => 0.0,
    }
}

pub fn describe(s: Skill, r: u8, power: f32, sk: &Skills) -> Vec<String> {
    let power = power * sk.fire_mult();
    let at = |r: u8| -> String {
        match s {
            Skill::LongbowShot => {
                let (a, b) = shot_dmg(r);
                format!("{}-{} DAMAGE, {:.0} TILES, +{:.0} FOCUS ON A HIT, FREE", (a * power) as i32, (b * power) as i32, ARROW_RANGE, FOCUS_HIT)
            }
            Skill::Volley => {
                let (a, b) = volley_dmg(r);
                format!("{} ARROWS OF {}-{} DAMAGE, {:.0} FOCUS", volley_count(r), (a * power) as i32, (b * power) as i32, volley_cost(r))
            }
            Skill::Stillness => format!(
                "STEADY: +{:.0}% DAMAGE; +{:.0}% FOCUS WHILE STILL",
                (STEADY_BONUS + still_bonus(r.max(1))) * 100.0,
                still_regen(r.max(1)) * 100.0
            ),
            Skill::StormArrow => {
                let (a, b) = storm_dmg(r);
                format!("{}-{} DAMAGE, CHAINS TO {} MORE FOES, {:.0} FOCUS", (a * power) as i32, (b * power) as i32, storm_chains(r), storm_cost(r))
            }
            Skill::ThunderTrap => format!("{} DAMAGE AROUND IT AND A STUN, UP TO {} TRAPS, {:.0} FOCUS", (trap_dmg(r) * power) as i32, TRAP_MAX, trap_cost(r)),
            Skill::StormHawk => format!(
                "{:.0} SEC: DIVES FOR {} DAMAGE; MARKED FOES TAKE +{:.0}% FROM YOUR ARROWS. {:.0} FOCUS",
                hawk_time(r),
                (hawk_dmg(r) * power) as i32,
                hunt_bonus(r) * 100.0,
                HAWK_COST
            ),
            Skill::PinningShot => {
                let (a, b) = pin_dmg(r);
                format!("{}-{} DAMAGE THROUGH EVERY FOE, PINS FOR {:.1} SEC, {:.0} FOCUS", (a * power) as i32, (b * power) as i32, pin_time(r), pin_cost(r))
            }
            Skill::GaleStep => format!("LEAP {:.1} TILES BACK, STEADY AT ONCE, {:.1} SEC COOLDOWN, {:.0} FOCUS", GALE_DIST, gale_cd(r), GALE_COST),
            Skill::Stormcaller => format!("{:.0}% OF ARROWS CALL LIGHTNING FOR {} DAMAGE", caller_chance(r.max(1)) * 100.0, (bolt_dmg(r.max(1)) * power) as i32),
            Skill::ArrowRain => format!("{} DAMAGE 5 TIMES A SECOND FOR {:.1} SEC, {:.0} FOCUS", (rain_dmg(r) * power) as i32, RAIN_TIME, rain_cost(r)),
            Skill::Tempest => format!("{:.1} SEC OF BOLTS FOR {} DAMAGE, STEADY THROUGHOUT, {:.0} FOCUS", tempest_time(r), (tempest_dmg(r) * power) as i32, tempest_cost(r)),
            _ => String::new(),
        }
    };
    let what = match s {
        Skill::LongbowShot => "DRAW THE BLACK YEW AND LOOSE. EVERY ARROW THAT LANDS STEADIES YOUR AIM. FREE.",
        Skill::Volley => "LOOSE A FAN OF ARROWS AT ONCE.",
        Skill::Stillness => "PASSIVE. PLANT YOUR FEET: YOUR FOCUS RETURNS FASTER, AND A STEADY ARROW STRIKES HARDER.",
        Skill::StormArrow => "AN ARROW WRAPPED IN COPPER WIRE: LIGHTNING LEAPS FROM ITS VICTIM TO THOSE NEARBY.",
        Skill::ThunderTrap => "SET A STORM-CRYSTAL TRAP. THE FIRST FOE TO STEP NEAR IS STRUCK BY THUNDER.",
        Skill::StormHawk => "CALL YOUR HAWK. IT DIVES ON YOUR PREY AND MARKS IT FOR YOUR ARROWS.",
        Skill::PinningShot => "A HEAVY BODKIN THAT DRIVES THROUGH EVERY FOE IN ITS PATH AND PINS THEM WHERE THEY STAND.",
        Skill::GaleStep => "A GUST CARRIES YOU AWAY FROM DANGER, AND YOU LAND ALREADY STEADY.",
        Skill::Stormcaller => "PASSIVE. THE SKY FOLLOWS YOUR ARROWS: SOME CALL DOWN LIGHTNING, AND SO DOES YOUR HAWK'S EVERY DIVE.",
        Skill::ArrowRain => "LOOSE INTO THE SKY: ARROWS FALL LIKE RAIN OVER THE GROUND YOU CHOOSE.",
        Skill::Tempest => "STAND IN THE EYE OF THE STORM. LIGHTNING HUNTS EVERY FOE AROUND YOU, AND YOUR AIM NEVER WAVERS.",
        _ => "",
    };
    let mut v = vec![what.to_string()];
    if r > 0 {
        v.push(format!("RANK {r}: {}", at(r)));
    }
    if r < MAX_RANK {
        v.push(format!("NEXT RANK: {}", at(r + 1)));
    }
    v
}

// ------------------------------------------------------------------ fletching (gems in her weapon)

/// What the gems in her weapon do to her arrows: the sum of each kind's grades.
#[derive(Default, Clone, Copy, Debug, PartialEq)]
pub struct Fletching {
    /// Ruby: seconds of burning.
    pub burn: f32,
    /// Sapphire: frost.
    pub frost: f32,
    /// Topaz: extra chance to call lightning.
    pub storm: f32,
    /// Emerald: foes pierced.
    pub pierce: usize,
    /// Amethyst: knockback (tiles).
    pub knock: f32,
    /// Diamond: chance of a double-damage strike.
    pub crit: f32,
    /// Skull: share of damage drunk as life.
    pub leech: f32,
}

pub fn fletching(gear: &crate::items::Gear) -> Fletching {
    let mut f = Fletching::default();
    let Some(w) = gear.worn[0].as_ref() else {
        return f;
    };
    for g in &w.gems {
        let k = g.grade.max(1) as f32;
        match g.kind % 7 {
            0 => f.burn += 0.6 * k,
            1 => f.frost += 0.06 * k,
            2 => f.storm += 0.04 * k,
            3 => f.pierce += 1,
            4 => f.knock += 0.15 * k,
            5 => f.crit += 0.03 * k,
            _ => f.leech += 0.005 * k,
        }
    }
    f
}

// ------------------------------------------------------------------ effects

#[derive(Clone, Copy, PartialEq, Debug, serde::Serialize, serde::Deserialize)]
pub enum ArrowKind {
    Plain,
    Storm,
    Pin,
    /// Falling from the sky (Arrow Rain): drawn only, no flight.
    Rain,
}

/// An arrow in flight.
#[derive(serde::Serialize, serde::Deserialize)]
pub struct Arrow {
    pub x: f32,
    pub y: f32,
    pub ux: f32,
    pub uy: f32,
    pub left: f32,
    pub lo: f32,
    pub hi: f32,
    pub power: f32,
    pub kind: ArrowKind,
    /// Foes it may still pass through after the next one (u8::MAX: all of them).
    pub pierce: u8,
    pub hit: Vec<usize>,
    /// The basic shot: Focus back on a hit.
    pub basic: bool,
    pub rank: u8,
}

/// A thunder trap on the ground.
#[derive(serde::Serialize, serde::Deserialize)]
pub struct Trap {
    pub x: f32,
    pub y: f32,
    pub t: f32,
    pub dmg: f32,
}

/// A bolt of lightning drawn for a moment: from the sky (x0 == x1) or leaping between foes.
#[derive(serde::Serialize, serde::Deserialize)]
pub struct Zap {
    pub x0: f32,
    pub y0: f32,
    pub x1: f32,
    pub y1: f32,
    pub sky: bool,
    pub t: f32,
    pub seed: u32,
}

/// Her hawk.
#[derive(serde::Serialize, serde::Deserialize)]
pub struct Hawk {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub vx: f32,
    pub vy: f32,
    pub life: f32,
    pub cd: f32,
    pub dmg: f32,
    pub rank: u8,
    pub target: Option<usize>,
    pub ang: f32,
}

/// Arrows falling over a circle.
#[derive(serde::Serialize, serde::Deserialize)]
pub struct Rain {
    pub x: f32,
    pub y: f32,
    pub t: f32,
    pub tick: f32,
    pub dmg: f32,
}

/// Everything the Warden has in flight (one list per hero, swapped with her in co-op: party.rs).
#[derive(Default, serde::Serialize, serde::Deserialize)]
pub struct Quiver {
    pub arrows: Vec<Arrow>,
    pub traps: Vec<Trap>,
    pub zaps: Vec<Zap>,
    pub hawks: Vec<Hawk>,
    pub rains: Vec<Rain>,
}

impl Quiver {
    pub fn clear(&mut self) {
        *self = Quiver::default();
    }
    /// Joins another hero's (for drawing); returns where theirs began.
    pub fn merge(&mut self, o: &mut Quiver) -> [usize; 5] {
        let lens = [self.arrows.len(), self.traps.len(), self.zaps.len(), self.hawks.len(), self.rains.len()];
        self.arrows.append(&mut o.arrows);
        self.traps.append(&mut o.traps);
        self.zaps.append(&mut o.zaps);
        self.hawks.append(&mut o.hawks);
        self.rains.append(&mut o.rains);
        lens
    }
    /// Hands back what `merge` joined.
    pub fn split(&mut self, lens: [usize; 5]) -> Quiver {
        Quiver {
            arrows: self.arrows.split_off(lens[0]),
            traps: self.traps.split_off(lens[1]),
            zaps: self.zaps.split_off(lens[2]),
            hawks: self.hawks.split_off(lens[3]),
            rains: self.rains.split_off(lens[4]),
        }
    }
}

impl Game {
    pub(crate) fn is_warden(&self) -> bool {
        self.p.skills.class == crate::skills::Class::Warden
    }

    /// Steady: she has stood her ground long enough (or rides out a Tempest).
    pub(crate) fn steady(&self) -> bool {
        self.is_warden() && (self.p.still_t >= STEADY_TIME || self.p.tempest_t > 0.0)
    }

    fn wd_pose(&mut self, pose: &'static str, t: f32) {
        self.cast_pose(t);
        self.p.pose = pose;
    }

    fn aim(&self, tx: f32, ty: f32) -> (f32, f32) {
        let (dx, dy) = (tx - self.p.x, ty - self.p.y);
        let l = (dx * dx + dy * dy).sqrt().max(0.01);
        (dx / l, dy / l)
    }

    /// Looses one arrow along (ux, uy).
    #[allow(clippy::too_many_arguments)]
    fn loose(&mut self, ux: f32, uy: f32, (lo, hi): (f32, f32), kind: ArrowKind, pierce: u8, basic: bool, rank: u8) {
        let steady = self.steady();
        let extra = if steady { 1 } else { 0 } + fletching(&self.p.gear).pierce as u8;
        let pierce = if pierce == u8::MAX { u8::MAX } else { pierce.saturating_add(extra) };
        let (px, py) = (self.p.x, self.p.y);
        self.qv.arrows.push(Arrow {
            x: px + ux * 0.4,
            y: py + uy * 0.4,
            ux,
            uy,
            left: ARROW_RANGE,
            lo,
            hi,
            power: self.fire_power(),
            kind,
            pierce,
            hit: vec![],
            basic,
            rank,
        });
    }

    /// The Longbow Shot: free, her basic blow, and what she does out of Focus.
    pub(crate) fn longbow_shot(&mut self, tx: f32, ty: f32) {
        if self.p.cast_cd > 0.0 {
            return;
        }
        let r = self.p.skills.rank(Skill::LongbowShot).max(1);
        self.wd_pose("attack", DRAW_TIME);
        self.sfx.push(Sfx::Swing);
        self.stats.casts += 1;
        let (ux, uy) = self.aim(tx, ty);
        self.loose(ux, uy, shot_dmg(r), ArrowKind::Plain, 0, true, r);
    }

    pub(crate) fn cast_warden(&mut self, s: Skill, tx: f32, ty: f32, r: u8) {
        if self.p.cast_cd > 0.0 {
            return;
        }
        match s {
            Skill::LongbowShot => self.longbow_shot(tx, ty),
            Skill::Volley => self.volley(tx, ty, r),
            Skill::StormArrow => self.storm_arrow(tx, ty, r),
            Skill::ThunderTrap => self.thunder_trap(tx, ty, r),
            Skill::StormHawk => self.storm_hawk(r),
            Skill::PinningShot => self.pinning_shot(tx, ty, r),
            Skill::GaleStep => self.gale_step(tx, ty, r),
            Skill::ArrowRain => self.arrow_rain(tx, ty, r),
            Skill::Tempest => self.tempest(r),
            _ => {}
        }
    }

    fn volley(&mut self, tx: f32, ty: f32, r: u8) {
        self.p.mana -= volley_cost(r);
        self.wd_pose("attack", DRAW_TIME * 1.1);
        self.sfx.push(Sfx::Swing);
        self.stats.casts += 1;
        let (ux, uy) = self.aim(tx, ty);
        let n = volley_count(r);
        let a0 = uy.atan2(ux);
        let spread = 0.12;
        for k in 0..n {
            let a = a0 + (k as f32 - (n - 1) as f32 * 0.5) * spread;
            self.loose(a.cos(), a.sin(), volley_dmg(r), ArrowKind::Plain, 0, false, r);
        }
    }

    fn storm_arrow(&mut self, tx: f32, ty: f32, r: u8) {
        self.p.mana -= storm_cost(r);
        self.wd_pose("attack", DRAW_TIME);
        self.sfx.push(Sfx::Cast);
        self.stats.casts += 1;
        let (ux, uy) = self.aim(tx, ty);
        self.loose(ux, uy, storm_dmg(r), ArrowKind::Storm, 0, false, r);
    }

    fn pinning_shot(&mut self, tx: f32, ty: f32, r: u8) {
        self.p.mana -= pin_cost(r);
        self.wd_pose("attack", DRAW_TIME * 1.3);
        self.sfx.push(Sfx::Shot);
        self.stats.casts += 1;
        let (ux, uy) = self.aim(tx, ty);
        self.loose(ux, uy, pin_dmg(r), ArrowKind::Pin, u8::MAX, false, r);
    }

    fn thunder_trap(&mut self, tx: f32, ty: f32, r: u8) {
        let (px, py) = (self.p.x, self.p.y);
        let (mut cx, mut cy) = (tx, ty);
        let (dx, dy) = (cx - px, cy - py);
        let l = (dx * dx + dy * dy).sqrt();
        if l > TRAP_RANGE {
            cx = px + dx / l * TRAP_RANGE;
            cy = py + dy / l * TRAP_RANGE;
        }
        if !self.d.walkable(cx.floor() as i32, cy.floor() as i32) || !self.d.los(px, py, cx, cy) {
            self.say("NO GROUND FOR A TRAP THERE".into());
            self.p.cast_cd = 0.3;
            return;
        }
        self.p.mana -= trap_cost(r);
        self.wd_pose("trap", 0.45);
        self.sfx.push(Sfx::Cast);
        self.stats.casts += 1;
        if self.qv.traps.len() >= TRAP_MAX {
            self.qv.traps.remove(0);
        }
        let dmg = trap_dmg(r) * self.fire_power();
        self.qv.traps.push(Trap { x: cx, y: cy, t: 0.0, dmg });
    }

    fn storm_hawk(&mut self, r: u8) {
        self.p.mana -= HAWK_COST;
        self.wd_pose("cast", 0.4);
        self.sfx.push(Sfx::Cast);
        let (px, py) = (self.p.x, self.p.y);
        let dmg = hawk_dmg(r) * self.fire_power();
        if let Some(h) = self.qv.hawks.first_mut() {
            h.life = hawk_time(r);
            h.dmg = dmg;
            h.rank = r;
        } else {
            self.qv.hawks.push(Hawk { x: px, y: py, z: 40.0, vx: 0.0, vy: 0.0, life: hawk_time(r), cd: 0.6, dmg, rank: r, target: None, ang: 0.0 });
            let (x, y) = (self.p.x, self.p.y);
            self.floater(x, y, "KREEE!".into(), rgb(0xd8c090));
        }
    }

    fn gale_step(&mut self, tx: f32, ty: f32, r: u8) {
        self.p.mana -= GALE_COST;
        self.p.skills.cooldown[Skill::GaleStep as usize] = gale_cd(r);
        self.wd_pose("cast", 0.25);
        self.sfx.push(Sfx::Swing);
        let (px, py) = (self.p.x, self.p.y);
        // Away from where she aims (she keeps facing it).
        let (ux, uy) = self.aim(tx, ty);
        // The gust throws back what was at her feet.
        for i in self.in_circle(px, py, 1.6) {
            self.hit_mob(i, 1.0, 0.0, 0.4, Some((px, py, 1.2)), false);
        }
        let (mut x, mut y) = (px, py);
        move_circle(&self.d, &mut x, &mut y, -ux * GALE_DIST, -uy * GALE_DIST, PLAYER_R);
        (self.p.x, self.p.y) = (x, y);
        self.p.path.clear();
        self.p.goal = None;
        self.p.still_t = STEADY_TIME;
        for k in 0..12 {
            let t = k as f32 / 12.0;
            self.parts.push(Particle { x: px + (x - px) * t, y: py + (y - py) * t, z: 6.0 + 10.0 * (t * std::f32::consts::PI).sin(), vx: 0.0, vy: 0.0, vz: 4.0, life: 0.4, max: 0.4, kind: PKind::Smoke });
        }
    }

    fn arrow_rain(&mut self, tx: f32, ty: f32, r: u8) {
        let (px, py) = (self.p.x, self.p.y);
        let (mut cx, mut cy) = (tx, ty);
        let (dx, dy) = (cx - px, cy - py);
        let l = (dx * dx + dy * dy).sqrt();
        if l > RAIN_RANGE {
            cx = px + dx / l * RAIN_RANGE;
            cy = py + dy / l * RAIN_RANGE;
        }
        if !self.d.los(px, py, cx, cy) {
            self.say("NO CLEAR SKY THERE".into());
            self.p.cast_cd = 0.3;
            return;
        }
        self.p.mana -= rain_cost(r);
        self.wd_pose("sky", 0.55);
        self.sfx.push(Sfx::Swing);
        self.stats.casts += 1;
        let dmg = rain_dmg(r) * self.fire_power();
        self.qv.rains.push(Rain { x: cx, y: cy, t: RAIN_TIME, tick: 0.35, dmg });
    }

    fn tempest(&mut self, r: u8) {
        self.p.mana -= tempest_cost(r);
        self.p.skills.cooldown[Skill::Tempest as usize] = TEMPEST_CD;
        self.wd_pose("cast", 0.6);
        self.sfx.push(Sfx::Boom);
        self.p.tempest_t = tempest_time(r);
        self.p.tempest_dmg = tempest_dmg(r) * self.fire_power();
        self.p.tempest_tick = 0.2;
        self.say("THE TEMPEST!".into());
        let (px, py) = (self.p.x, self.p.y);
        self.lights.push(Light { x: px, y: py, r: 200.0, s: 1.0, life: 0.5, max: 0.5 });
    }

    /// A bolt from the sky onto (x, y): everything within a little way is struck.
    pub(crate) fn sky_bolt(&mut self, x: f32, y: f32, dmg: f32) {
        let seed = self.rng.range(0, 1 << 20) as u32;
        self.qv.zaps.push(Zap { x0: x, y0: y, x1: x, y1: y, sky: true, t: 0.0, seed });
        self.lights.push(Light { x, y, r: 90.0, s: 1.1, life: 0.2, max: 0.2 });
        self.sfx.push(Sfx::Boom);
        self.shake = self.shake.max(0.12);
        for i in self.in_circle(x, y, BOLT_RADIUS) {
            self.hit_mob(i, dmg, 0.0, 0.3, None, true);
        }
        for k in 0..8 {
            let a = k as f32 / 8.0 * std::f32::consts::TAU;
            self.parts.push(Particle { x, y, z: 4.0, vx: a.cos() * 3.0, vy: a.sin() * 3.0, vz: 12.0, life: 0.3, max: 0.3, kind: PKind::Magic });
        }
    }

    /// One of her arrows strikes foe `i`.
    fn arrow_hit(&mut self, i: usize, a_dmg: f32, kind: ArrowKind, basic: bool, rank: u8, from: (f32, f32)) {
        if !self.mobs[i].alive() {
            return;
        }
        let fl = fletching(&self.p.gear);
        let mut dmg = a_dmg;
        if self.steady() {
            dmg *= 1.0 + STEADY_BONUS + still_bonus(self.p.skills.rank(Skill::Stillness));
        }
        // The hawk's mark.
        if self.mobs[i].hunted > 0.0 {
            let hr = self.qv.hawks.first().map_or(self.p.skills.rank(Skill::StormHawk), |h| h.rank);
            dmg *= 1.0 + hunt_bonus(hr.max(1));
        }
        let crit = fl.crit > 0.0 && self.rng.chance(fl.crit);
        if crit {
            dmg *= 2.0;
            let (x, y) = (self.mobs[i].x, self.mobs[i].y);
            self.floater(x, y, "TRUE!".into(), rgb(0xe8f8ff));
        }
        let (stun, knock) = match kind {
            ArrowKind::Pin => (pin_time(rank), Some((from.0, from.1, 0.6 + fl.knock))),
            _ => (0.15, if fl.knock > 0.0 { Some((from.0, from.1, fl.knock)) } else { None }),
        };
        let (mx, my) = (self.mobs[i].x, self.mobs[i].y);
        self.hit_mob(i, dmg, fl.burn, stun, knock, true);
        if fl.frost > 0.0 && self.mobs[i].alive() {
            self.add_frost(i, fl.frost);
        }
        if fl.leech > 0.0 {
            self.p.hp = (self.p.hp + dmg * fl.leech).min(self.p.max_hp);
        }
        if basic {
            self.p.mana = (self.p.mana + FOCUS_HIT).min(self.p.max_mana);
        }
        self.p.fight_t = crate::valkyrie::FIGHT_TIME;
        // Storm arrows: the lightning leaps on to the nearest foes.
        if kind == ArrowKind::Storm {
            let mut from_at = (mx, my);
            let mut struck = vec![i];
            let mut d = dmg * 0.75;
            for _ in 0..storm_chains(rank) {
                let next = self
                    .foes_where(|m| (m.x - from_at.0).powi(2) + (m.y - from_at.1).powi(2) < CHAIN_RANGE * CHAIN_RANGE)
                    .into_iter()
                    .filter(|j| !struck.contains(j))
                    .min_by(|&a, &b| {
                        let da = (self.mobs[a].x - from_at.0).powi(2) + (self.mobs[a].y - from_at.1).powi(2);
                        let db = (self.mobs[b].x - from_at.0).powi(2) + (self.mobs[b].y - from_at.1).powi(2);
                        da.total_cmp(&db)
                    });
                let Some(j) = next else { break };
                let (jx, jy) = (self.mobs[j].x, self.mobs[j].y);
                let seed = self.rng.range(0, 1 << 20) as u32;
                self.qv.zaps.push(Zap { x0: from_at.0, y0: from_at.1, x1: jx, y1: jy, sky: false, t: 0.0, seed });
                self.hit_mob(j, d, 0.0, 0.2, None, true);
                struck.push(j);
                from_at = (jx, jy);
                d *= 0.85;
            }
            self.lights.push(Light { x: mx, y: my, r: 60.0, s: 0.8, life: 0.15, max: 0.15 });
        }
        // Stormcaller (and topaz in the bow): the sky answers.
        let call = caller_chance(self.p.skills.rank(Skill::Stormcaller)) + fl.storm;
        if call > 0.0 && kind != ArrowKind::Rain && self.rng.chance(call) {
            let dmg = bolt_dmg(self.p.skills.rank(Skill::Stormcaller).max(1)) * self.fire_power();
            self.sky_bolt(mx, my, dmg);
        }
        // Stormborn (ancient power): every fifth arrow that lands calls lightning.
        if self.has_power(crate::items::P_STORMBORN) {
            self.p.arrows_landed = self.p.arrows_landed.wrapping_add(1);
            if self.p.arrows_landed % 5 == 0 {
                let dmg = bolt_dmg(self.p.skills.rank(Skill::Stormcaller).max(3)) * self.fire_power();
                self.sky_bolt(mx, my, dmg);
            }
        }
    }

    /// Focus and Steady, arrows, traps, the hawk, the rain and the Tempest, every tick.
    pub(crate) fn update_warden(&mut self) {
        for m in self.mobs.iter_mut() {
            m.hunted = (m.hunted - DT).max(0.0);
        }
        self.update_arrows();
        self.update_traps();
        self.update_hawks();
        self.update_rains();
        for z in self.qv.zaps.iter_mut() {
            z.t += DT;
        }
        self.qv.zaps.retain(|z| z.t < 0.22);
        if !self.is_warden() {
            return;
        }
        // Standing her ground.
        if self.p.moving {
            self.p.still_t = 0.0;
        } else {
            self.p.still_t += DT;
        }
        self.p.fight_t = (self.p.fight_t - DT).max(0.0);
        let mregen = 1.0 + self.p.bonus.frac(crate::items::Stat::ManaRegen, 200);
        let focus = if !self.p.moving || self.p.tempest_t > 0.0 {
            FOCUS_STILL * (1.0 + still_regen(self.p.skills.rank(Skill::Stillness))) * mregen
        } else if self.p.fight_t > 0.0 {
            -FOCUS_MOVE
        } else {
            FOCUS_CALM * mregen
        };
        self.p.mana = (self.p.mana + focus * DT).clamp(0.0, self.p.max_mana);
        // The Tempest.
        if self.p.tempest_t > 0.0 {
            self.p.tempest_t -= DT;
            self.p.tempest_tick -= DT;
            let (px, py) = (self.p.x, self.p.y);
            if self.tick % 4 == 0 {
                let a = self.rng.f() * std::f32::consts::TAU;
                let rr = self.rng.f() * TEMPEST_RADIUS;
                self.parts.push(Particle { x: px + a.cos() * rr, y: py + a.sin() * rr, z: 50.0, vx: 1.5, vy: 0.5, vz: -60.0, life: 0.5, max: 0.5, kind: PKind::Frost });
            }
            if self.p.tempest_tick <= 0.0 {
                self.p.tempest_tick = 0.35;
                let foes = self.in_circle(px, py, TEMPEST_RADIUS);
                if !foes.is_empty() {
                    let i = foes[self.rng.range(0, foes.len() as i32) as usize];
                    let (x, y, d) = (self.mobs[i].x, self.mobs[i].y, self.p.tempest_dmg);
                    self.sky_bolt(x, y, d);
                }
            }
        }
    }

    fn update_arrows(&mut self) {
        let mut k = 0;
        while k < self.qv.arrows.len() {
            let step = ARROW_SPEED * DT;
            let a = &self.qv.arrows[k];
            let (nx, ny) = (a.x + a.ux * step, a.y + a.uy * step);
            if !self.d.see_through(nx.floor() as i32, ny.floor() as i32) || a.left <= 0.0 {
                let (x, y) = (a.x, a.y);
                self.qv.arrows.swap_remove(k);
                self.spray_at(x, y, PKind::Bone, 10.0);
                continue;
            }
            let (x0, y0) = (a.x, a.y);
            {
                let a = &mut self.qv.arrows[k];
                a.x = nx;
                a.y = ny;
                a.left -= step;
            }
            let a = &self.qv.arrows[k];
            let hit = a.hit.clone();
            let struck = self
                .foes_where(|m| {
                    // Along the swept segment this tick.
                    let (mx, my) = (m.x - x0, m.y - y0);
                    let along = (mx * a.ux + my * a.uy).clamp(0.0, step);
                    let (cx, cy) = (x0 + a.ux * along, y0 + a.uy * along);
                    (m.x - cx).powi(2) + (m.y - cy).powi(2) < (m.r + 0.25).powi(2)
                })
                .into_iter()
                .filter(|i| !hit.contains(i))
                .collect::<Vec<_>>();
            let mut gone = false;
            for i in struck {
                let a = &self.qv.arrows[k];
                let (lo, hi, power, kind, basic, rank) = (a.lo, a.hi, a.power, a.kind, a.basic, a.rank);
                let dmg = self.rng.rf(lo, hi) * power;
                self.qv.arrows[k].hit.push(i);
                self.arrow_hit(i, dmg, kind, basic, rank, (x0 - self.qv.arrows[k].ux, y0 - self.qv.arrows[k].uy));
                let a = &mut self.qv.arrows[k];
                if a.pierce == 0 {
                    gone = true;
                    break;
                }
                if a.pierce != u8::MAX {
                    a.pierce -= 1;
                }
            }
            if gone {
                self.qv.arrows.swap_remove(k);
            } else {
                k += 1;
            }
        }
    }

    fn update_traps(&mut self) {
        let mut k = 0;
        while k < self.qv.traps.len() {
            let tr = &mut self.qv.traps[k];
            tr.t += DT;
            let (x, y, t, dmg) = (tr.x, tr.y, tr.t, tr.dmg);
            if t > TRAP_LIFE {
                self.qv.traps.remove(k);
                continue;
            }
            if t >= TRAP_ARM && !self.foes_where(|m| (m.x - x).powi(2) + (m.y - y).powi(2) < (TRAP_TRIGGER + m.r).powi(2)).is_empty() {
                self.qv.traps.remove(k);
                let seed = self.rng.range(0, 1 << 20) as u32;
                self.qv.zaps.push(Zap { x0: x, y0: y, x1: x, y1: y, sky: true, t: 0.0, seed });
                self.lights.push(Light { x, y, r: 120.0, s: 1.2, life: 0.3, max: 0.3 });
                self.sfx.push(Sfx::Boom);
                self.shake = self.shake.max(0.25);
                for i in self.in_circle(x, y, TRAP_RADIUS) {
                    self.hit_mob(i, dmg, 0.0, 1.0, Some((x, y, 0.4)), true);
                }
                for n in 0..16 {
                    let a = n as f32 / 16.0 * std::f32::consts::TAU;
                    self.parts.push(Particle { x, y, z: 4.0, vx: a.cos() * 5.0, vy: a.sin() * 5.0, vz: 8.0, life: 0.35, max: 0.35, kind: PKind::Magic });
                }
                continue;
            }
            k += 1;
        }
    }

    fn update_hawks(&mut self) {
        let (px, py) = (self.p.x, self.p.y);
        let caller = self.p.skills.rank(Skill::Stormcaller);
        let mut dives = vec![];
        let mut k = 0;
        while k < self.qv.hawks.len() {
            let h = &mut self.qv.hawks[k];
            h.life -= DT;
            h.cd -= DT;
            if h.life <= 0.0 {
                self.qv.hawks.remove(k);
                continue;
            }
            let tgt = h.target.filter(|&i| i < self.mobs.len() && self.mobs[i].alive() && self.mobs[i].charm <= 0.0);
            match tgt {
                Some(i) => {
                    // Diving.
                    let (dx, dy) = (self.mobs[i].x - h.x, self.mobs[i].y - h.y);
                    let l = (dx * dx + dy * dy).sqrt().max(0.01);
                    h.vx += (dx / l * 12.0 - h.vx) * 6.0 * DT;
                    h.vy += (dy / l * 12.0 - h.vy) * 6.0 * DT;
                    h.z = (h.z - 90.0 * DT).max(10.0);
                    if l < self.mobs[i].r + 0.4 {
                        dives.push((i, h.dmg));
                        h.target = None;
                        h.cd = HAWK_DIVE_CD;
                    }
                }
                None => {
                    // Circling over her, looking for prey.
                    h.ang += 1.6 * DT;
                    let (gx, gy) = (px + h.ang.cos() * 1.8, py + h.ang.sin() * 1.8);
                    h.vx += ((gx - h.x) * 3.0 - h.vx) * 4.0 * DT;
                    h.vy += ((gy - h.y) * 3.0 - h.vy) * 4.0 * DT;
                    h.z = (h.z + 60.0 * DT).min(40.0);
                    h.target = None;
                    if h.cd <= 0.0 {
                        let (hx, hy) = (h.x, h.y);
                        h.target = (0..self.mobs.len())
                            .filter(|&i| {
                                let m = &self.mobs[i];
                                m.alive() && m.charm <= 0.0 && !crate::breakables::is_prop(m.kind) && (m.x - px).powi(2) + (m.y - py).powi(2) < HAWK_RANGE * HAWK_RANGE
                            })
                            .min_by(|&a, &b| {
                                let ma = &self.mobs[a];
                                let mb = &self.mobs[b];
                                // Prey already marked last; then the nearest to the hawk.
                                let da = (ma.x - hx).powi(2) + (ma.y - hy).powi(2) + if ma.hunted > 0.0 { 100.0 } else { 0.0 };
                                let db = (mb.x - hx).powi(2) + (mb.y - hy).powi(2) + if mb.hunted > 0.0 { 100.0 } else { 0.0 };
                                da.total_cmp(&db)
                            });
                    }
                }
            }
            let h = &mut self.qv.hawks[k];
            h.x += h.vx * DT;
            h.y += h.vy * DT;
            k += 1;
        }
        for (i, dmg) in dives {
            if !self.mobs[i].alive() {
                continue;
            }
            let (x, y) = (self.mobs[i].x, self.mobs[i].y);
            if self.mobs[i].hunted <= 0.0 {
                self.floater(x, y, "MARKED".into(), rgb(0xd8c090));
            }
            self.mobs[i].hunted = HUNT_TIME;
            self.hit_mob(i, dmg, 0.0, 0.3, None, true);
            if caller > 0 {
                let d = bolt_dmg(caller) * self.fire_power() * 0.6;
                self.sky_bolt(x, y, d);
            }
        }
    }

    fn update_rains(&mut self) {
        let mut hits = vec![];
        for r in self.qv.rains.iter_mut() {
            r.t -= DT;
            r.tick -= DT;
            if r.tick <= 0.0 && r.t > 0.0 {
                r.tick = 0.2;
                hits.push((r.x, r.y, r.dmg));
            }
        }
        self.qv.rains.retain(|r| r.t > 0.0);
        for (x, y, dmg) in hits {
            for i in self.in_circle(x, y, RAIN_RADIUS) {
                self.hit_mob(i, dmg, 0.0, 0.05, None, false);
            }
            for _ in 0..3 {
                let a = self.rng.f() * std::f32::consts::TAU;
                let rr = self.rng.f().sqrt() * RAIN_RADIUS;
                self.spray_at(x + a.cos() * rr, y + a.sin() * rr, PKind::Bone, 2.0);
            }
        }
    }

    /// Her arrows, traps, hawk, rain and lightning (render.rs draws them after the world).
    pub(crate) fn draw_warden(&self, scr: &mut Screen, to_scr: &dyn Fn(f32, f32) -> (i32, i32)) {
        use crate::gfx::{mix, Fx};
        let (shx, shy) = scr.shake;
        // Rain: a dark circle and short streaks falling in it.
        for r in &self.qv.rains {
            let (cx, cy) = to_scr(r.x, r.y);
            let rx = (RAIN_RADIUS * crate::iso::TW * 0.5) as i32;
            crate::render::blend_ellipse(scr, cx + shx, cy + shy, rx, rx / 2, rgb(0x101418), 0.25);
            crate::render::ring(scr, cx + shx, cy + shy, rx, rx / 2, rgb(0x6a6050));
            for n in 0..14u32 {
                let h = n.wrapping_mul(2654435761).wrapping_add(self.tick as u32 * 40503);
                let fx = ((h >> 4) % 1000) as f32 / 1000.0 * 2.0 - 1.0;
                let fy = ((h >> 14) % 1000) as f32 / 1000.0 * 2.0 - 1.0;
                if fx * fx + fy * fy > 1.0 {
                    continue;
                }
                let (x, y) = (cx + (fx * rx as f32) as i32 + shx, cy + (fy * rx as f32 * 0.5) as i32 + shy);
                let fall = ((self.tick as u32 + n * 7) % 10) as i32 * 4;
                crate::render::line(scr, x + 2, y - 44 + fall, x, y - 36 + fall, rgb(0xb0a890));
            }
        }
        for t in &self.qv.traps {
            let (sx, sy) = to_scr(t.x, t.y);
            let armed = t.t >= TRAP_ARM;
            match self.art.item("warden_trap") {
                Some(s) => scr.blit(s, sx + shx, sy + 4 + shy, Fx::default()),
                None => {
                    scr.disc(sx + shx, sy - 1 + shy, 4, rgb(0x3a3430));
                    scr.disc(sx + shx, sy - 1 + shy, 2, rgb(0xb07040));
                }
            }
            if armed {
                let pulse = 0.4 + 0.3 * ((self.tick as f32) * 0.25 + t.x).sin();
                scr.glow(sx + shx, sy - 3 + shy, 6.0, rgb(0xb080ff), pulse);
            }
        }
        for a in &self.qv.arrows {
            let (sx, sy) = to_scr(a.x, a.y);
            let (ex, ey) = crate::iso::to_screen(a.ux * 0.55, a.uy * 0.55);
            let (ax, ay) = (sx + shx, sy - 20 + shy);
            let (tx, ty) = (ax + ex as i32, ay + ey as i32);
            let shaft = match a.kind {
                ArrowKind::Storm => rgb(0xc08050),
                ArrowKind::Pin => rgb(0x5a4a3a),
                _ => rgb(0x8a6a44),
            };
            crate::render::line(scr, ax - ex as i32, ay - ey as i32, tx, ty, shaft);
            scr.pset(ax - ex as i32, ay - ey as i32 - 1, rgb(0x1a1a1a));
            scr.pset(tx, ty, rgb(0xd0d4d8));
            match a.kind {
                ArrowKind::Storm => scr.glow(tx, ty, 7.0, rgb(0xb080ff), 0.9),
                ArrowKind::Pin => scr.glow(tx, ty, 4.0, rgb(0xe0e0e0), 0.4),
                _ => {}
            }
        }
        for h in &self.qv.hawks {
            let (sx, sy) = to_scr(h.x, h.y);
            let (x, y) = (sx + shx, sy - h.z as i32 + shy);
            crate::render::blend_ellipse(scr, sx + shx, sy + shy, 6, 2, crate::gfx::BLACK, 0.3);
            let flap = (self.tick / 5) % 2 == 0;
            let name = if flap { "warden_hawk" } else { "warden_hawk2" };
            let fx = Fx::default();
            match self.art.item(name).or_else(|| self.art.item("warden_hawk")) {
                Some(s) => scr.blit(s, x, y + s.h / 2, fx),
                None => {
                    let f = if flap { 3 } else { -2 };
                    scr.fill(x - 2, y - 1, 5, 3, rgb(0x5a4028));
                    for k in 1..=7 {
                        scr.pset(x - 2 - k, y - f * k / 7, rgb(0x8a6a40));
                        scr.pset(x + 2 + k, y - f * k / 7, rgb(0x8a6a40));
                    }
                    scr.pset(x, y - 2, rgb(0xe8d8a0));
                }
            }
        }
        // Hunted foes: a feather over their heads.
        for m in self.mobs.iter().filter(|m| m.hunted > 0.0 && m.alive()) {
            let (sx, sy) = to_scr(m.x, m.y);
            let (x, y) = (sx + shx, sy - 54 + shy);
            scr.glow(x, y, 6.0, rgb(0xd8c090), 0.4);
            crate::render::line(scr, x - 2, y + 3, x + 2, y - 3, rgb(0xe8d8b0));
            scr.pset(x - 1, y - 1, rgb(0x8a6a40));
            scr.pset(x + 1, y + 1, rgb(0x8a6a40));
        }
        // Lightning: a jagged violet-white bolt down from the sky, or across between foes.
        for z in &self.qv.zaps {
            let fade = 1.0 - z.t / 0.22;
            let (x1, y1) = to_scr(z.x1, z.y1);
            let (x0, y0) = if z.sky { (x1 + ((z.seed % 21) as i32 - 10), y1 - 140) } else { let p = to_scr(z.x0, z.y0); (p.0, p.1 - 20) };
            let y1 = if z.sky { y1 - 4 } else { y1 - 20 };
            let n = if z.sky { 9 } else { 5 };
            let mut prev = (x0, y0);
            let core = mix(rgb(0x8060d0), rgb(0xfaf6ff), fade);
            for k in 1..=n {
                let t = k as f32 / n as f32;
                let j = if k == n { 0 } else { ((z.seed.wrapping_mul(2654435761).wrapping_add(k as u32 * 97 + (self.tick / 2) as u32 * 13)) % 13) as i32 - 6 };
                let p = (x0 + ((x1 - x0) as f32 * t) as i32 + j, y0 + ((y1 - y0) as f32 * t) as i32);
                crate::render::line(scr, prev.0 + shx, prev.1 + shy, p.0 + shx, p.1 + shy, core);
                crate::render::line(scr, prev.0 + 1 + shx, prev.1 + shy, p.0 + 1 + shx, p.1 + shy, mix(rgb(0x402880), core, 0.5));
                scr.glow(p.0 + shx, p.1 + shy, 6.0, rgb(0x9070ff), 0.5 * fade);
                prev = p;
            }
            if z.sky {
                scr.glow(x1 + shx, y1 + shy, 16.0 * fade + 4.0, rgb(0xd0c0ff), 0.9 * fade);
            }
        }
        // The Tempest: a storm cloud over her.
        if self.is_warden() && self.p.tempest_t > 0.0 {
            let (sx, sy) = to_scr(self.p.x, self.p.y);
            let (x, y) = (sx + shx, sy - 96 + shy);
            match self.art.item("warden_cloud") {
                Some(s) => scr.blit(s, x, y + s.h / 2, Fx::default()),
                None => {
                    for k in 0..5 {
                        crate::render::blend_ellipse(scr, x - 20 + k * 10, y + (k % 2) * 3, 12, 6, rgb(0x262630), 0.8);
                    }
                }
            }
            if (self.tick / 3) % 5 == 0 {
                scr.glow(x, y, 26.0, rgb(0xa080ff), 0.4);
            }
        }
        // Steady: a faint ring at her feet.
        if self.steady() && !matches!(self.state, crate::game::State::Dead(_)) {
            let (sx, sy) = to_scr(self.p.x, self.p.y);
            crate::render::ring(scr, sx + shx, sy + shy, 12, 5, rgb(0x8a9a60));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{Game, Input};
    use crate::mobs::{Kind, Mob, MobState};
    use crate::skills::Class;

    fn wd_game() -> Game {
        let mut g = Game::new(5, crate::gfx::SH_WIDE);
        g.debug_goto(crate::world::LevelId::Overworld);
        g.set_class(Class::Warden);
        g.mobs.clear();
        g.p.base_hp = 5000.0;
        g.p.recalc();
        g.p.hp = g.p.max_hp;
        g
    }

    fn foe(g: &mut Game, kind: Kind, dx: f32, dy: f32) -> usize {
        let mut m = Mob::new(kind, g.p.x + dx, g.p.y + dy, 1.0, &mut g.rng);
        m.max_hp = 5000.0;
        m.hp = 5000.0;
        m.state = MobState::Idle;
        g.mobs.push(m);
        g.mobs.len() - 1
    }

    fn clear_spot(g: &mut Game) {
        for _ in 0..4000 {
            let (x, y) = (g.rng.rf(3.0, g.d.w as f32 - 3.0), g.rng.rf(3.0, g.d.h as f32 - 3.0));
            if !g.safe_contains(x, y, 8.0) && (0..16).all(|k| {
                let a = k as f32 / 16.0 * std::f32::consts::TAU;
                [1.0f32, 2.5, 4.0, 6.0].iter().all(|r| !g.d.blocked(x + a.cos() * r, y + a.sin() * r, 0.4))
            }) {
                (g.p.x, g.p.y) = (x, y);
                return;
            }
        }
        panic!("no open floor");
    }

    fn fly(g: &mut Game, ticks: usize) {
        for _ in 0..ticks {
            g.update_warden();
        }
    }

    #[test]
    fn the_warden_has_her_own_tree() {
        let sk = Skills::new(Class::Warden);
        assert_eq!(sk.rank(Skill::LongbowShot), 1);
        assert_eq!(sk.actives(), vec![Skill::LongbowShot]);
        assert_eq!(sk.tree().len(), 11);
        for s in sk.tree() {
            assert!(is_warden(*s));
            assert!(!describe(*s, 1, 1.0, &sk).is_empty());
        }
        let mut sk = Skills { points: 3, ..Skills::new(Class::Warden) };
        assert!(sk.learn(Skill::Volley, 1));
        let back = Skills::load_text(&sk.save_text()).unwrap();
        assert_eq!(back.class, Class::Warden);
        assert_eq!(back.rank(Skill::Volley), 1);
    }

    #[test]
    fn arrows_fly_strike_and_stop_at_the_first_foe() {
        let mut g = wd_game();
        clear_spot(&mut g);
        let a = foe(&mut g, Kind::Wolf, 4.0, 0.0);
        let b = foe(&mut g, Kind::Wolf, 6.0, 0.0);
        g.p.mana = 0.0;
        g.p.still_t = 0.0;
        g.p.moving = true; // not steady: no pierce
        g.longbow_shot(g.p.x + 10.0, g.p.y);
        assert_eq!(g.mobs[a].hp, 5000.0, "nothing is hit before the arrow gets there");
        g.p.moving = true;
        for _ in 0..40 {
            g.update_arrows();
        }
        assert!(g.mobs[a].hp < 5000.0, "the first wolf is struck");
        assert_eq!(g.mobs[b].hp, 5000.0, "a plain arrow stops in its first foe");
        assert!((g.p.mana - FOCUS_HIT).abs() < 0.01, "a hit gives Focus back: {}", g.p.mana);
    }

    #[test]
    fn standing_still_makes_her_steady_and_refills_focus() {
        let mut g = wd_game();
        clear_spot(&mut g);
        g.p.mana = 0.0;
        assert!(!g.steady());
        g.p.moving = false;
        fly(&mut g, 60);
        assert!(g.steady(), "still for a second");
        assert!(g.p.mana > 8.0, "Focus came back: {}", g.p.mana);
        // Steady arrows pierce one more foe.
        let a = foe(&mut g, Kind::Wolf, 4.0, 0.0);
        let b = foe(&mut g, Kind::Wolf, 5.5, 0.0);
        g.longbow_shot(g.p.x + 10.0, g.p.y);
        for _ in 0..40 {
            g.update_arrows();
        }
        assert!(g.mobs[a].hp < 5000.0 && g.mobs[b].hp < 5000.0, "steady arrows pierce");
        // Moving in a fight drains Focus.
        g.p.mana = 50.0;
        g.p.moving = true;
        g.p.fight_t = 5.0;
        fly(&mut g, 60);
        assert!(g.p.mana < 50.0, "moving in a fight drains Focus");
        assert!(!g.steady());
    }

    #[test]
    fn volley_fans_out_and_storm_arrows_chain() {
        let mut g = wd_game();
        clear_spot(&mut g);
        g.p.mana = 100.0;
        g.volley(g.p.x + 5.0, g.p.y, 5);
        assert_eq!(g.qv.arrows.len(), volley_count(5));
        g.qv.arrows.clear();
        g.p.cast_cd = 0.0;
        let a = foe(&mut g, Kind::Wolf, 4.0, 0.0);
        let b = foe(&mut g, Kind::Wolf, 4.0, 2.5);
        let c = foe(&mut g, Kind::Wolf, 5.8, 0.0);
        g.storm_arrow(g.p.x + 8.0, g.p.y, 3);
        for _ in 0..40 {
            g.update_arrows();
        }
        assert!(g.mobs[a].hp < 5000.0);
        assert!(g.mobs[b].hp < 5000.0 && g.mobs[c].hp < 5000.0, "the lightning leapt on");
        assert!(!g.qv.zaps.is_empty());
    }

    #[test]
    fn pinning_shot_goes_through_all_and_pins() {
        let mut g = wd_game();
        clear_spot(&mut g);
        g.p.mana = 100.0;
        let ids: Vec<usize> = (0..4).map(|k| foe(&mut g, Kind::Wolf, 1.8 + k as f32 * 1.3, 0.0)).collect();
        g.pinning_shot(g.p.x + 10.0, g.p.y, 1);
        for _ in 0..50 {
            g.update_arrows();
        }
        for i in ids {
            assert!(g.mobs[i].hp < 5000.0, "pierced");
            assert!(g.mobs[i].stun > 0.5, "pinned");
        }
    }

    #[test]
    fn traps_wait_then_thunder() {
        let mut g = wd_game();
        clear_spot(&mut g);
        g.p.mana = 100.0;
        let (px, py) = (g.p.x, g.p.y);
        g.thunder_trap(px + 4.0, py, 1);
        assert_eq!(g.qv.traps.len(), 1);
        fly(&mut g, 40);
        assert_eq!(g.qv.traps.len(), 1, "no foe, no thunder");
        let w = foe(&mut g, Kind::Wolf, 4.5, 0.0);
        fly(&mut g, 2);
        assert!(g.qv.traps.is_empty(), "sprung");
        assert!(g.mobs[w].hp < 5000.0 && g.mobs[w].stun > 0.5);
        // No more than three.
        for k in 0..5 {
            g.p.cast_cd = 0.0;
            g.thunder_trap(px + 2.0, py + k as f32 * 0.3, 1);
        }
        assert_eq!(g.qv.traps.len(), TRAP_MAX);
    }

    #[test]
    fn the_hawk_dives_and_marks_for_her_arrows() {
        let mut g = wd_game();
        clear_spot(&mut g);
        g.p.mana = 100.0;
        let w = foe(&mut g, Kind::Wolf, 3.0, 0.0);
        g.storm_hawk(1);
        fly(&mut g, 240);
        assert!(g.mobs[w].hp < 5000.0, "the hawk struck");
        assert!(g.mobs[w].hunted > 0.0, "and marked it");
        // Marked foes take more from her arrows.
        let hp = g.mobs[w].hp;
        g.p.moving = true;
        g.arrow_hit(w, 10.0, ArrowKind::Plain, false, 1, (g.p.x, g.p.y));
        let marked = hp - g.mobs[w].hp;
        g.mobs[w].hunted = 0.0;
        let hp = g.mobs[w].hp;
        g.arrow_hit(w, 10.0, ArrowKind::Plain, false, 1, (g.p.x, g.p.y));
        let plain = hp - g.mobs[w].hp;
        assert!(marked > plain, "{marked} vs {plain}");
    }

    #[test]
    fn gale_step_leaps_back_steady_and_rain_and_tempest_strike() {
        let mut g = wd_game();
        clear_spot(&mut g);
        g.p.mana = 100.0;
        let (px, py) = (g.p.x, g.p.y);
        g.gale_step(px + 5.0, py, 1);
        assert!(g.p.x < px - 2.0, "leapt back: {} from {px}", g.p.x);
        assert!(g.steady(), "lands steady");
        // Arrow rain over a pack.
        g.p.cast_cd = 0.0;
        let a = foe(&mut g, Kind::Wolf, 5.0, 0.5);
        let b = foe(&mut g, Kind::Wolf, 5.0, -0.5);
        let (x, y) = (g.mobs[a].x, g.mobs[a].y - 0.5);
        g.arrow_rain(x, y, 1);
        fly(&mut g, 160);
        assert!(g.mobs[a].hp < 5000.0 && g.mobs[b].hp < 5000.0);
        // The Tempest strikes around her.
        g.p.cast_cd = 0.0;
        g.p.mana = 100.0;
        let (ha, hb) = (g.mobs[a].hp, g.mobs[b].hp);
        g.tempest(1);
        assert!(g.steady());
        for _ in 0..120 {
            g.update(&Input::default());
        }
        assert!(g.mobs[a].hp < ha || g.mobs[b].hp < hb, "bolts fell");
    }

    #[test]
    fn gems_in_her_weapon_tip_her_arrows() {
        let mut g = wd_game();
        assert_eq!(fletching(&g.p.gear), Fletching::default());
        let mut w = g.p.gear.worn[0].clone().unwrap_or_else(|| crate::items::set_item(0, 0));
        w.sockets = 3;
        w.gems = vec![
            crate::items::Gem { kind: 0, grade: 2 },
            crate::items::Gem { kind: 3, grade: 1 },
            crate::items::Gem { kind: 5, grade: 3 },
        ];
        g.p.gear.worn[0] = Some(w);
        let f = fletching(&g.p.gear);
        assert!(f.burn > 1.0, "ruby burns");
        assert_eq!(f.pierce, 1, "emerald pierces");
        assert!((f.crit - 0.09).abs() < 0.001, "diamond strikes true");
        // Ruby arrows set foes alight.
        clear_spot(&mut g);
        let w = foe(&mut g, Kind::Wolf, 2.0, 0.0);
        g.arrow_hit(w, 10.0, ArrowKind::Plain, false, 1, (g.p.x, g.p.y));
        assert!(g.mobs[w].burn > 0.0);
    }
}

