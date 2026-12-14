# Prefab pieces: hand-made parts in random maps (plan, 2026-10-09)

The user, 2026-10-09: random maps and the level editor shouldn't fight each other. Picked: **prefab pieces**, the
Diablo 2 way. You design rooms, camps, boss arenas and set pieces in the level editor; the game stitches them
into each map at random. Every playthrough stays different, but what you meet is hand-designed.

Status: **phases 1 and 2 built (2026-12-10 / 2026-12-13, branch `prefabs`), phase 2 waiting for review.** Built in
phases, with a review after each.

## How it works today

- Every level is generated from a seed (the hero's world seed, the difficulty, and a new seed when an act is
  rekindled), so maps differ between heroes, difficulties and rekindlings.
- A level saved from the editor into `levels/` replaces the random one completely: that level is then the same
  every time. `levels/generated/` holds seed-7 exports, for reference and as starting points.
- `src/mapcheck.rs` builds every level over many seeds and all difficulties and checks that everything can be
  reached (stairs, doors, roads, bosses, people, pickups) and nothing stands in a wall. It runs with the tests
  (4 seeds, about 1,500 levels); `MAPCHECK_SEEDS=200` sweeps about 75,000.

## The prefab

A small JSON map made in the editor (the level format, cut down: `docs/LEVEL_FORMAT.md`):

- **Tiles and props:** floor, walls, scenery, as in a level.
- **Connectors:** marked openings on its edges where corridors or roads join it. The generator only places a
  prefab where its connectors line up with the map, so it can never seal anything off.
- **Markers** instead of fixed things: *monster pack* (the level's own kinds), *champion pack*, *elite*, *boss*,
  *chest*, *shrine*, *breakables*, *loot pile*, *light*. Each is rolled when the map is built, so a camp is
  laid out the same but holds different foes and treasure.
- **Tags:** which acts and themes it suits; what it is (*room*, *camp*, *crossroads*, *boss arena*,
  *set piece*); how often it may appear (weight, at most N per level); whether it may be turned and mirrored
  (four turns times a mirror gives eight variants from one design).

Files live in `prefabs/<act>/` and are built into the game like levels are (`build.rs`).

## The generator

- **Dungeons:** the room-and-corridor layout stays random. Each room is either filled from a prefab that fits
  its size and theme, or left plain. Boss floors take a *boss arena* prefab for the last room when there is one.
- **Overland areas:** prefabs are dropped as points of interest (camps, ruins, shrines, set pieces) on open
  ground away from the roads and exits, and the roads are routed past them.
- **Fallback:** with no prefab that fits, the generator builds the room or spot as it does today, so the game
  works with any number of prefabs, from none up.
- **Safety:** after placing prefabs the map goes through the same tidy pass and reachability check as now
  (`world::tidy`, `mapcheck`), and the map check also runs every prefab in many maps.

## The editor

- A **Prefab** mode: a small canvas (8x8 to 32x32), the same tile/prop/monster palettes, plus connector and
  marker tools, and the tags.
- **Preview:** drop the prefab into a random map of its act and roll seeds to see it in place.
- **Check:** warns if a connector can't reach the others, or a marker sits in a wall.
- Saving a whole level stays possible, for maps that should be the same every time (towns, special lairs).

## Phases

1. **Format and stamping:** the prefab file, loading and embedding, placing prefabs into dungeon rooms
   (connectors, turning and mirroring, markers), and the map check over prefabs. A few test prefabs written by
   hand.
2. **The editor's Prefab mode:** drawing, connectors, markers, tags, preview with a seed slider, the checks.
3. **Overland points of interest and boss arenas.**
4. **A starter set per act:** about 6-10 prefabs for each act's dungeons and wilds (camps, shrines, crossroads,
   arenas), made by Claude in the editor's format, for the user to change or add to.

## Open questions for later

- Should some prefabs be guaranteed per act (a set piece you always meet once), or all purely random?
- Should Act 7's surges be allowed to reshape prefab rooms, or should prefabs count as stilled ground?

## Phase 1: built (2026-12-10)

`src/prefab.rs`, six starter prefabs in `prefabs/`, embedded by `build.rs` (a `prefabs/` folder where the game
runs, or `$ASHEN_PREFABS`, adds to them or replaces one of the same name; no rebuild needed).

- **Connectors, simplified for rooms:** a prefab fills the middle of a room and leaves the room's outer ring of
  floor alone. Every corridor joins a room at its edge, so the ring links them all, and a prefab can't seal
  anything off. Loading refuses a prefab whose open ground doesn't reach its own edge. Real connectors wait
  for phase 3 (overland points of interest), where there is no ring.
- **Format** (version 1): `name`, `themes` (empty: any dungeon), `weight`, `max` per floor, `turn` (8 ways:
  four turns times a mirror), `tiles` (2-16 a side) and `props` (by art name on `o` cells). Tiles: `.` floor,
  `#` wall, `~` water, `%` lava, `d` the act's own scenery (gravestones, ice crystals, cog piles, coral,
  angel statues...), `o` under a prop. Markers: `p` pack, `c` champion pack, `e` elite + minions, `s` shrine,
  `b` breakables, `g` loot pile (gold, maybe a potion). The plan's *light* marker is left out (the game has
  no lights to place); *boss* waits for phase 3's arenas.
- **Generator:** dungeon floors only. Each room but the first and last has a 40% chance of a prefab that suits
  the theme and fits inside its ring, at most 4 per floor, picked by weight, turned at random. Prefab rooms
  skip the random pack, breakables and pools. Prefab champions and elites are promoted in `build_for` with the
  level's other elites, so a level file exported from a generated map stays plain.
- **Starter set:** `pillar_hall` (champions), `statue_rows` (the act's scenery), `shrine_alcove`,
  `flooded_hall` (wet dungeons), `lava_forge` (hot dungeons, an elite), `treasure_cache` (guarded loot).
- **Checks:** every prefab, every way round, in the smallest room it fits: the ring and all open ground stay
  reachable, monsters and loot stand on open ground, props stay off the ring. Bad files are refused (and
  reported on the console). The 200-seed map sweep (`MAPCHECK_SEEDS=200`, about 75,000 maps) passes.
- **Snapshots:** `prefab_0`, `_3`, `_8`, `_12`, `_17`, `_20` (the first prefab room in six dungeons).

## Phase 2: built (2026-12-13)

`tools/level-editor/prefab.html`, the editor's **Prefab mode** (a **Prefab mode** button in the level editor, or
`scripts/level-editor.ps1 -Prefab`). Its own page beside the level editor, sharing `catalog.js` and the thumbnails,
so whole-level editing is untouched.

- **Drawing:** a 2-16 canvas inside its room ring (drawn, labelled, not editable). Ground: floor, wall, water, lava,
  act scenery (`d`, shown as the preview act's own). Markers as lettered badges. Props from the catalog by name,
  on their own `o` cells (painting over one removes it). Brush 1-3, Shift-drag rectangles, erase, undo/redo.
- **Tags:** name (letters, digits, `_`, `-`: it's the file name), themes by act (none = any dungeon), weight, max per
  floor, turn and mirror.
- **Previews:** *Every way round* shows each of the eight turns in the smallest room it fits, markers rolled as
  the game rolls them (the dungeon's monsters, champion and elite rings, the act's shrine, breakables, gold).
  *In a map* is a sketch of a random dungeon of the chosen look with the prefab in every room it fits, with a
  seed slider and Roll. It follows the game's rules (room sizes, centring inside the ring, turning) but not its
  exact layout; for the real thing use `--prefab`.
- **Checks:** the same rules the game's loader uses (sides, characters, weight, max, known themes and props,
  props on their own cells, every `o` covered, open ground that reaches the edge, with sealed cells shown red),
  plus warnings: too big for any room, no markers, several elites or shrines, more lava than floor. Save asks
  before writing a file the game would refuse.
- **Files:** open the `prefabs/` folder (Chrome / Edge) and save straight into it, or open / download / drop a
  file. Files over 64 KB or not shaped like a prefab are refused; nothing from a file is put into the page as HTML.
- **In the game:** `--prefab <name>` puts that prefab in every dungeon room it fits (any theme, ignoring `max`) and
  starts you in the first one, in a dungeon it suits. `--prefab <name> --snapshot <dir>` writes
  `prefab_<name>.bmp` instead, a picture without playing. An unknown name lists the loaded ones.
- **Game side:** prefab names are now limited to letters, digits, `_` and `-` (they become file names). The
  catalog export gains each act's scenery and each dungeon's monsters, for the previews. New test: a file in the
  editor's shape loads, and unsafe names are refused (239 tests).
