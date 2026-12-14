# CLAUDE.md — Ashen Sanctum

Project rules and reference. Read this before every major change.

## Platform and technology

- Isometric Diablo 2-style action RPG. Borrow ideas from Flare (flarerpg.org), but this is our own engine.
- Rust + SDL2, software framebuffer (no GPU code). Same toolchain as Elemental Legends.
- Framebuffer 640x360 on desktop (16:9), 640x480 on the ANBERNIC RG35XX H (`--tall`, the default on aarch64).
- Distribution: PortMaster-compatible aarch64 package (`scripts/build-handheld.sh`).
- Builds run in WSL **Ubuntu** (`wsl -d Ubuntu`); the default WSL distro (LocalDEV) is broken.
  From Windows: `wsl -d Ubuntu -e bash scripts/wsl-build.sh`, `scripts/wsl-run.sh <args>`, `scripts/wsl-test.sh`.
- Keep the handheld's performance budget in mind (the draw is ~1–2 ms on desktop x86).

## Code layout

- `game.rs`: Game state, level swapping (`go_to`, parked levels), player, combat, pickups, dialogue flow.
- `mobs.rs`: monster definitions (`def`), AI incl. boss abilities, enemy shots, ground hazards.
- `world.rs`: `Level`, overworld + Hollowmere generation, the Act 2 Frostmarch + Kaldholm, the Act 3 Mistwood
  + Mournhold, the Act 4 Mechanus + Last Escapement, dungeon floors, portals (incl. the `Pass(n)` gates
  between acts: Pass(n) leads to act n), props, `DUNGEONS` (4-7 Act 2, 8-11 Act 3, 12-15 Act 4; `act` field).
  `LevelId::act()` / `LevelId::land(act)` / `overland()`: use them instead of checking `Overworld`.
  Act plans: `docs/ACT2_PLAN.md`, `docs/ACT3_PLAN.md`; Act 4 ideas and plan: `docs/ACT4_IDEAS.md`.
  Bosses can send one-off orders to the game through `Mob.cue` (rewind, file away), see `Game::mob_cues`.
- `story.rs`: quest stages, NPC dialogue, shop wares, epilogue.
- `levels.rs` + `build.rs`: JSON level files (folder override, embedded at build, generator fallback).
  Editor: `tools/level-editor/index.html`. Format: `docs/LEVEL_FORMAT.md`. Keep the editor's catalog
  (kinds, footprints, validation) in sync with `levels.rs` when adding props/monsters/NPCs.
- `druid.rs`: the Druid class (docs/DRUID_CLASS.md): mana + `p.balance` (Decay -1 .. Bloom +1); poison lives on
  `Mob.poison / poison_t / plagued`; her allies are charmed `Rat`, `MossWolf` (carried in `go_to`), `ThornWarden`.
- `reaper.rs`: the Reaper class (docs/REAPER_CLASS.md). Souls are `p.mana` (10 per soul, `soul_cap()`);
  `reaper_kill` (from `kill`) releases drifting souls; scholar spirits are timed charmed `Kind::Scholar`.
- `berserker.rs`: the Berserker class (docs/BERSERKER_CLASS.md). Rage is `p.mana` (no regen); her wolf is a
  permanent charmed `Kind::DireWolf` kept by `keep_wolf` and stripped from a level on `go_to`.
- `valkyrie.rs`: the Valkyrie class (docs/VALKYRIE_CLASS.md), the first melee hero. Valor is `p.mana`
  (starts empty, no regen); `reach_of()` marks melee skills for attack-move in `update_player`.
- `inventor.rs`: the Inventor class (docs/INVENTOR_CLASS.md). Heat is `p.mana` upside down (capacity left).
- `vampire.rs`: the Vampire class (docs/VAMPIRE_CLASS.md). Each class has its own 11-skill tree
  (`Class::tree()`); `Game::taken()` and `Game::drain()` handle fire vs blood damage.
- `warden.rs`: the Storm Warden class (docs/WARDEN_CLASS.md), the bow hero. Focus is `p.mana`; Steady after
  standing still (`p.still_t`); her arrows, traps, hawk and bolts live in `Game::qv` (`Quiver`, in `HeroState`).
- `skills.rs`: skill points, ranks, slots, Inferno / Fire Nova / Warmth, the skill tree screen. Plan for
  the remaining skills: `docs/SKILLS_PLAN.md` (all 3 steps done: 11 skills).
- `items.rs`: equipment (bases, affixes, uniques, rarity rolls, bag + worn gear, `Bonus` totals).
  `inventory.rs`: the inventory screen. Player max life / mana = `base_hp` / `base_mana` + gear, via
  `Player::recalc()` (call it after any gear, level or seal change).
- `music.rs`: synthesised music loops; `audio.rs` mixes them with the SFX (`Game::music_track` picks one).
- `render.rs`: all drawing (world, lighting, HUD, dialogue, overlays). `art.rs` themes and stand-in art.
- Unit tests cover the world graph, stairs, the whole story, shop/healer, death, XP, run/food.

## Controls (keep both schemes working)

- Mouse (D2 style): left click moves / attacks the hovered monster, right click casts at the cursor,
  Shift + left click casts in place, F / Space cast, R toggles run, Q / E potions, Tab map.
- Pad (twin-stick): left stick moves, right stick aims and casts, A / X / R1 / RT casts (auto-targets the
  nearest visible foe when the right stick is centred), B toggles run / walk, L1 / LT health potion, Y mana potion,
  START confirms, SELECT toggles the map, SELECT + START quits.
- Out of mana, the cast button fires the free Ember Bolt (never a dead button).
- No dash (the user tried it and preferred D2's run + stamina). Survival: stamina and food meters (like Elemental Legends' food).

## Art pipeline

- **Style rules: `D:\projects\AshenSanctum-art\STYLE.md`. Read it before generating anything.**
  Short version: realistic proportions with small heads like the mage (never chibi / big heads;
  presets `heroic` or `realistic_*`, prompt suffix "small head, realistic adult body proportions,
  long legs"), green goblins instead of imps, and check every animation for glowing effects
  (`FIX` / `TRIM` in pack.py).

- Art lives in `D:\projects\AshenSanctum-art` (PixelLab API, key in the `PIXELLAB_API_KEY` user env var;
  never print it). `tools/gen.py` generates, `tools/pack.py` packs sheets + `sheets/manifest.json`,
  `scripts/import_art.py` (in this repo) embeds them into `src/art_gen.rs` + `assets/art/*.bin`.
- Characters: 8-direction isometric, `create-character-with-8-directions` standard mode (1 generation),
  animations with `animate-character` v3 (1 generation per direction, ~3–6 min each, one job at a time).
  Request 5 directions (S, SE, E, NE, N); `pack.py` mirrors the other 3.
- Tiles: `create-isometric-tile`, 32 px (32x16 diamond). Walls are one block stacked 3x by `pack.py`.
- Anything missing falls back to the code-drawn sprites in `src/sprites.rs`.
- Paintings (act cards, endings, hero-select backdrop): `tools/paintings.py` (PixelLab Pro `generate-image-v2`,
  688x384, 25 generations each), packed as items `paint_*`, drawn by `render::draw_painting` / `draw_act_card`.
- MVP art budget: ~400 generations (user-approved 2026-09-30). Log: `generated/ashen_usage.log`,
  `python tools/gen.py spent`.

## Development rules

- Before every major change: read this file and IMPLEMENTATION_STATUS.md, inspect the implementation.
- Verify with `scripts/test.sh` (unit tests, 6-minute bot self-test, snapshots) and look at the
  snapshot frames. Headless checks do not prove feel; say so rather than marking things played.
- Verify the handheld cross-build still succeeds.
- Update IMPLEMENTATION_STATUS.md and commit verified milestones.
