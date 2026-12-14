# Implementation Status — Ashen Sanctum

Last updated: 2026-10-01

## Verification levels

| Level | Meaning |
|---|---|
| **H** | Headless-verified: `scripts/test.sh` (unit tests + a bot playing 6 minutes through the real game loop, input, collisions and renderer) passes |
| **S** | Screenshot-reviewed: rendered frames from `--snapshot` inspected by eye |
| **D** | Desktop-played: run interactively in the SDL window on desktop (WSL) |
| **HW** | Verified on the ANBERNIC RG35XX H hardware |

Headless checks prove logic and render output. They do **not** prove feel, timing, audio, or
handheld performance. The desktop window has been launched (SDL video, renderer and audio open
without errors) but not played by a human yet. Nothing is HW yet.

## Builds

| Item | Status |
|---|---|
| Desktop build (`scripts/dev-build.sh`) | Builds clean, no warnings |
| Handheld cross-build (`scripts/build-handheld.sh`) | Succeeds: aarch64 ELF + `dist/AshenSanctum-aarch64.zip` |
| Running on RG35XX H | **Not yet verified (needs hardware)**. Desktop draw is ~1–2 ms per frame; the handheld's A53 should stay well under 16 ms but that's untested |

## MVP (2026-09-30)

| Feature | Status | Notes |
|---|---|---|
| Isometric renderer: 32x16 tiles, depth-sorted walls/actors, 640x360 wide / 640x480 tall | H S | Front walls (floor behind them) are cut down to a ledge, D2 style; walls in front of the mage dither see-through |
| Lighting: player light radius, fireball and explosion lights, additive fire | H S | Static base light map (camera follows the player) + per-light adds |
| Procedural dungeon: 14 rooms, 2-wide corridors, loops, pillars | H S | Unit test: every floor tile reachable, floors never touch the void (39 seeds) |
| Fireball: 5 mana, splash, burning DoT, knockback, hit recovery, scorch decals | H S | |
| Monsters: zombie (slow/tough), skeleton (fast/fragile); idle wander, LOS aggro, pack aggro, A* chase, wind-up swings | H S | |
| Loot: gold, health/mana potions; HUD globes, potions, skill slot, D2 monster name bar | H S | |
| Level cleared → descend (harder, bigger packs); death → restart | H | |
| Ember Bolt: free fallback when out of mana (3–5 dmg, single target, 0.4 s cast, no burn/stun) | H S | Unit test: fires with no mana, costs nothing, fireball returns with mana |
| Run / walk toggle with stamina (D2 style): walk 4.3, run 6.5 tiles/s; winded at 0 until 20 | H S | Unit test: run faster, drains, winded, recovers, toggle. Replaced the dash (user preference) |
| Food / hunger: drains 0.35/s (0.8 running); starving drains life, stops life regen, halves stamina regen. Apple/bread/roast (PixelLab) placed per level + monster drops; left on the floor when full | H S | Unit test: starving hurts, eating feeds, full leaves food, levels have food. Bot survives 6 min eating 7 times |
| Automap (Tab / SELECT) | H S | Explored walls + seen foes; every foe shows once 5 or fewer remain |
| Controls: mouse click-to-move / right-click cast; twin-stick pad with auto-aim | H (bot uses the stick path) | Mouse path needs a D check |
| Synth SFX (cast, boom, hit, hurt, death, swing, pickup, drink, descend) | built | Not listened to yet |
| Art: PixelLab 8-direction mage (idle/walk/cast), zombie + skeleton (idle/walk/attack), isometric floors + wall | S | 5 directions generated per animation, 3 mirrored. `pack.py` trims frames where PixelLab drifted and keys out a stray background |

## World expansion (2026-09-30)

| Feature | Status | Notes |
|---|---|---|
| Overworld 112x112: forests (noise), rocks, bushes, roads to 4 entrances, 30 roaming packs, wild food | H S | Unit test: every entrance reachable from town, NPCs not in walls, no monsters in town |
| Hollowmere: palisade with gates, 4 houses, stall, well, campfire; safe zone (no casting, no hunger, monsters give up) | H S | Front palisade cut low like dungeon front walls |
| NPCs: Elder (story), Gerta (shop), Aldric (heal), Rolf + 4 villagers (hints, villagers stroll) | H S | Talk by clicking or cast/confirm nearby; dialogue with pages and options (keys, pad, mouse) |
| Story: elder -> 3 Wardens -> seals -> Sanctum unsealed -> Ash King -> epilogue | H S | Unit test plays the whole quest line |
| 4 dungeons (2/2/3/3 floors), themes, stairs, levels persist, town portal after bosses | H S | Unit tests: stairs/boss per floor, entrance <-> floors <-> overworld round trip |
| Monsters: wolf, imp (flees when kin die), skeleton archer (ranged, keeps distance) | H S | Generated rotations; walk/attack animations queued |
| Bosses: Bone Warden (summons), Plague Warden (poison pools), Hex Warden (3-bolt volleys, blink, archer adds), Ash King (bolt spreads, ash nova, enrage + imps) | H S | Stand-in art (scaled/tinted) until their PixelLab sheets land |
| XP / character levels, seal power-ups, quest log, area names, boss bar, death -> wake in town (-10% gold), victory screen | H S | |

## Fire skills, step 1 (2026-10-01)

| Feature | Status | Notes |
|---|---|---|
| Skill points (1 per level, 1 per seal), ranks 1-10, tier gates, prerequisites | H | Unit tests: learning rules, save/load |
| Two slots (L primary / R secondary), 1-4 and R1 to pick, HUD slots + points button | H S | |
| Skill tree screen (K / hold SELECT / click the HUD); world pauses while open | H S | Keys, pad and mouse |
| Inferno (channelled cone), Fire Nova (ring + knockback), Warmth (passive regen) | H S | Unit tests for each |
| Fireball scales with its rank; Aldric respec for 50 x char level gold | H | Unit test |
| Old saves get the points they would have earned | H | |
| Step 2: Fire Wall (flame line, 0.2 s burn ticks), Blaze (fire trail while moving), Combust (detonates burning foes, scales with burn time, Fire Wall synergy); 3-tier tree | H S | Unit tests for each |
| Step 3: Meteor (1 s telegraph, burning ground, Fireball synergy), Fire Mastery (passive), Hydra and Ash Phoenix (cooldowns, HUD sweep); 4-tier tree | H S | Unit tests for each; balance untested by a human |

## Equipment (2026-10-01)

| Feature | Status | Notes |
|---|---|---|
| Items (`items.rs`): 19 base types over 8 slots, white / magic / rare / unique, 15 affixes scaling with item level, rare names, 7 uniques (one per boss) | H | Unit tests: rarity rules, deeper rolls higher, magic find, equip/swap/rings, save/load |
| Drops: 10% of kills, bosses drop their unique + 2 magic-or-better; walk-over pickup, full bag leaves it on the floor; floor labels in rarity colours | H S | Unit test: drop rate, boss loot, pickup, full bag |
| Inventory screen (`inventory.rs`, I / START / BAG button): paper doll, 10x3 bag, tooltips with comparison, totals; world pauses; sell in town, drop outside | H S | Unit tests: wear, take off, sell, drop |
| Gear stats applied: life, mana, fire %, armor (50 halves damage), regen, cast rate, move, stamina, hunger, + skills, gold, magic find, on-kill | H | |
| PixelLab inventory icons (19, bitforge side view) | S | `tools/items_art.py` in the art repo |
| `--cheats`: F9 char level, F10 loot | built | |
| Stash (30 slots) in the town inventory, Y/E bag <-> stash, saved | H S | Unit test: store, take, none outside town |
| Gerta's gear shelf (12 items around your level, restocks after a dungeon), buy at 4x the sell price, from the inventory screen | H S | Unit test: buy, stock kept, restock |
| Champion packs (blue, 1 modifier) and elites (gold name, 2 modifiers, minions); 6 modifiers; better drops; name bar shows modifiers | H S | `world::add_elites` runs on generated and hand-made levels. Unit test: counts, toughness, drops, fiery burst |

## Act 2: the Frostmarch (2026-10-02, in progress)

| Feature | Status | Notes |
|---|---|---|
| Acts: `LevelId::Frostmarch`, `act()` / `land()`, pass portals (closed until the Ash King), arrival by the pass / entrances, town portal and death return to the act's town, waypoints across acts | H S | Unit tests: pass closed/open, full Act 2 quest line, dying in the north |
| Frostmarch overland: Kaldholm palisade + longhouses, frozen lake, snowy forests, roads to 4 ice dungeons, 30 packs | H S | Unit test: everything reachable, no monsters in town |
| 4 dungeons (themes mines / icecaves / rime / glacier), 5 monsters, 4 bosses with abilities (slam + boulder, icicles + brood, ice volleys + frost floor + blink, frost breath + icicles) | H S | Bosses on stand-in art until their sheets land |
| Chill (frost slows moving / casting), cold creatures take +25% fire, troll regeneration | H | Unit test |
| Story: Captain Brenna, 3 Frost Runes, glacier seal, Rime Wyrm, second epilogue; Nightmare moved after the wyrm; saved (stage2, runes, act) | H | |
| Snowfall (gusting) on the Frostmarch, frost motes in ice dungeons | S | |
| Art: 8 tiles, 12 props, 13 characters, all 19 animations (a few glitchy directions trimmed in pack.py) | S | Snow road tile lightened, snow tiles softened in pack.py |
| Level editor catalog (themes, props, portals, monsters, NPCs, checks) | built | |

## Act 3: the Mistwood (2026-10-05, art in progress)

| Feature | Status | Notes |
|---|---|---|
| `LevelId::Mistwood`, east pass from the Frostmarch (`Pass(2)`, closed until the Rime Wyrm), back pass `Pass(1)` | H S | Unit test: full Act 3 quest line, saved and loaded in the Mistwood |
| Mistwood overland: Mournhold, haunted forest, graveyards, roads to 4 dungeons | H S | Themes mistwood / chapel / gallows / barrow / castle |
| 6 monsters (ghoul, werewolf, banshee, wisp, cultist, bat), 3 heralds + Count Vardak (duel, mist form, giant bat) | H S | Unit test: Vardak's mist and bat forms |
| Story: Abelard, 3 Blood Sigils, castle gate, third epilogue; Nightmare moved after Vardak | H | |
| Fog banks + green motes; Mist (waltz) and Crypt (organ) music | S | |
| Art: tiles, props, characters generating (`act3_art.py`); code fallbacks meanwhile | | |
| Level editor catalog (themes, props, portals, monsters, NPCs, per-land checks) | built | |

## Act 4: Mechanus (2026-10-05, art in progress)

| Feature | Status | Notes |
|---|---|---|
| `LevelId::Mechanus`, gear gate behind Castle Vardak (`Pass(3)`, still until Vardak dies), back gate `Pass(2)` | H S | Unit test: full Act 4 quest line, saved and loaded on Mechanus |
| Grinding Fields: the Last Escapement, an island of brass over the void (ragged rim, chasms), works props, conveyor roads to 4 dungeons | H S | World test: everything reachable |
| 6 monsters (brass scarab, inquisitor, gearwraith, spring-heeled jack, boiler brute, ordinal), 3 heralds + the Clockmaker (blade spirals, rewind, great engine with pendulum slams) | H S | Unit tests: rewind + engine phase, boiler burst |
| Story: Tally, 3 Winding Keys, the Heart's door, fourth epilogue; Nightmare moved after the Clockmaker | H | |
| Steam + sparks weather; Gears (harpsichord) and Engine music; slag hazard; steam / gear / spark shots | S | |
| `--act3` / `--act4` test characters (own save files) | H | |
| Art: tiles and props done (toned in pack.py); characters on stand-ins until `act4_art.py chars` runs | S | |
| Level editor catalog | built | |

## Front end (2026-10-05)

| Feature | Status | Notes |
|---|---|---|
| Title screen (painted background, logo, embers), character select (8 hero slots, portraits, delete with confirm), class select (3 cards, Inventor "coming soon"), naming (typed or random), options (music, controls) | H S | `menu.rs`; unit tests for the flow and hero files; test flags (--new, --act2, --vampire, --level) skip it |
| One save per hero (`heroes/<slot>.txt`, `name=` line); old save.txt migrates; Esc saves and returns to the heroes | H | |

## Act 4 time mechanics (2026-10-06)

| Feature | Status | Notes |
|---|---|---|
| Stop-clocks (`clockwork.rs`) in the Grinding Fields (5) and clockwork dungeons (3): walk into one to stop time for 8 s in a 4.5-tile circle (foes move at a third, wind up blows slowly); 14 s to rewind | H S | Unit test: placement, strike, slow, rewind |
| Ordinal formations: squads keep their posts behind the marshal as it turns to face you, march on a shared beat (40 ticks) and halt to fire together (20 ticks); in step they hold a shield wall (-30% damage); marshal dead = stunned, then broken for 6 s (+30% damage) | H S | Unit test: ranks close on their posts behind the marshal, shield wall, broken |
| Clockwork crows: fast, fragile flocks of 6-9 in the Grinding Fields and the Archive; jink as they come, then circle you pecking; drawn flying (bitforge art, `tools/crow_art.py`) | H S | Unit test: flocks spawn |
| Test bot plays any act: heads for that act's story-giver and dungeons (`bot_story_npc`, `bot_dungeon`), picks up herald tokens, hunts the boss, leaves finished dungeons, ignores allies; `scripts/bot-acts.sh` (every hero x act, 6 min) and `scripts/bot-long.sh <act> <hero> [min]` (kept alive, ASHEN_MINUTES/ASHEN_GOD/ASHEN_TRACE) | H | All 28 short runs pass; long runs finish Acts 1-4 (and roll into Nightmare) |
| Fixes found by the long runs: a boss's town portal could land between you and its token (now placed beyond the boss); area names repeated (NIGHTMARE) on every re-entry | H | |
| Law zones (3 overland, 2 per dungeon): BLADE (only close blows), ARROW (only blows from 4+ tiles), STILLNESS (only foes not moving); forbidden blows do 10% (grey numbers); lure foes out to fight freely | H S | Unit test covers all three laws and leaving the zone |

## Balance pass and endgame (2026-10-07)

| Feature | Status | Notes |
|---|---|---|
| Balance tools: `scripts/balance-runs.sh` (12-minute bot runs, all heroes x acts), `scripts/balance-bench.sh` (dummy DPS + a fixed pack per act) | S | |
| Balance: act-start power matches real play; monsters from Act 4 on scale with tier; bosses' life by act (`world::boss_life`); per-class damage (`skills::class_damage`); Sky Pirate / Inquisitor damage taken; ophanim volleys | H S | Before/after numbers in dist/balance_*.txt and bench_*.txt (not in git) |
| The Rekindling: a brazier in every town rebuilds a finished act's dungeons; bosses return without their relics or ending again | H S | Unit test |
| Ash Rifts: the Riftwarden (after Solanthos), endless tiers, 8 modifiers, the rift bar and a guardian, 10-minute timer unlocking the next tier, rewards | H S | Unit test |
| Ancient items: a rarity above Unique, unique stats x1.25-1.5 + one of 16 ancient powers (8 for anyone, 1 per hero) | H S | Unit test (Firestorm, save) |
| Embers of mastery: levels past 50 give Embers for 4 capped tracks (damage, life, fortune, speed) | H S | Unit test |

## Acts 5 and 6, polish, Android (2026-10-07)

| Feature | Status | Notes |
|---|---|---|
| Act 5, The Drowned Deep: the Sunken Reach + Brinehollow, tides (`tides.rs`), 7 sea monsters, Dregmoor / Nacre / the Angler Matriarch / the Leviathan, pearls (`docs/ACT5_ACT6_PLAN.md`) | H S | Unit tests: tides, siren pull, run-through, heralds' specials |
| Act 6, The Shattered Heavens: the Skyreach islands, chain bridges, airship docks, wind and real edges (`sky.rs`), 7 sky monsters, Vael / the Tempest Drake / the Ophan Prime / Solanthos, sun-shards, the ending; Nightmare now follows Solanthos | H S | Unit tests: gusts, falls, knockbacks over edges, airship, zealots, run-through |
| Inquisitor whip: 5.5-tile lash, damage along the wave, tip +50%, combo with overhead crack, new attack animation | H S | Unit tests |
| Polish: item level cap 50, bigger hero carousel on 4:3, quieter reef walls, floating fliers bob, anglerlurk remade | S | |
| Handhelds: PortMaster launcher + art (RG35XX, AYN Odin 2 on ROCKNIX), view picked from the screen's shape; Android APK (`android/`, `scripts/build-android.sh`, emulator test) | S | Emulator-tested only |

## HUD art (2026-10-06)

| Feature | Status | Notes |
|---|---|---|
| Carved stone-and-iron bottom panel with a skull crest; the angel holds the life globe, the gargoyle the class resource (OpenAI art, `tools/oai_hud.py` + `hud_pack.py`) | S | Code-drawn fallback if the art is missing |
| Animated globes: swirling liquid, rippling surface, rising bubbles, glass glint | S | |
| Re-laid out into the panel's 4 sockets: potions, stamina/food, skills, run/bag; XP line along the bottom; gold/level/relics moved to the top right | S | Clicks on the housings don't walk |

## Breakables (2026-10-06)

| Feature | Status | Notes |
|---|---|---|
| Crates, barrels and urns, a set per act (`breakables.rs`), in dungeon rooms and near outdoor entrances, never in town | H S | Unit tests: placement, deterministic |
| Any hit breaks them (they are mindless monsters): no AI, XP, kills, allies, corpses or bot targeting; immovable | H S | Unit tests: fireball, axe, never act |
| D2-style loot: 55% nothing, 20% gold, 10% potion, 8% food, 4% gem, 3% item | H | Unit test: rates |
| Art: 12 PixelLab props (`tools/breakables_art.py`) | S | |

## The Inquisitor class (2026-10-06)

| Feature | Status | Notes |
|---|---|---|
| Judgment resource (censer hits; more on cursed and branded foes); cursed = unholy kinds + bosses; Zeal haste | H S | Unit tests |
| 11 skills (`inquisitor.rs`): Censer Strike (2.6-tile reach), Brand of Judgment, Zealotry, Chain Lash, Hook, Iron Halo, Censer Sweep, Binding Chains, Chain Links, Purification, Final Judgment | H S | Unit tests cover every active and passive |
| Holy fire: white-gold burn from the censer, double on the cursed, ignores fire resistance, leaps from cursed corpses | H S | Unit test |
| Art: sprite (v2) + 4 animations; the halo (spikes and an arching band) and darkened-gold armor painted on every frame by `tools/inquisitor_halo.py`; portrait built from the sprite (`tools/inquisitor_portrait.py`) | S | The user's design |
| Bot: all four acts (`scripts/bot-hero.sh inquisitor`) | H | |

## Painted act cards and endings (2026-12-14)

| Feature | Status | Notes |
|---|---|---|
| A painting per act (PixelLab Pro, 688x384, `tools/paintings.py` in the art repo) on the loading card of any trip into another act, then an act card ("ACT IV", the town) that holds 3 s and fades into the scene; also after loading or starting a hero. Any button skips it after 0.5 s. Alone the world waits behind it; in a party it only shows | H S | Unit test: crossing acts, pause, skip, fade. Snapshots `act_card_*` |
| A painting per act ending behind the epilogue (`Game::ending_act`, `story::EPILOGUES`) | S | Snapshots `ending_1..7` |
| Hero select / new hero: a painted sanctuary of pedestals behind the cards | S | Snapshots `menu_*` |
| Fallbacks: no painting, the old plain loading card, black veil and title painting | H | |

## The Storm Warden class (2026-12-13)

| Feature | Status | Notes |
|---|---|---|
| Focus resource (fills standing still, drains moving in a fight); Steady after 0.5 s still: +20% damage, +1 pierce | H S | Unit tests |
| 11 skills (`warden.rs`): Longbow Shot, Volley, Stillness, Storm Arrow, Thunder Trap, Storm Hawk, Pinning Shot, Gale Step, Stormcaller, Arrow Rain, Tempest | H S | 9 unit tests cover every active and passive |
| Gem fletching (gems in the bow change her arrows), set STORMWATCH (4 pieces), power STORMBORN | H | Unit test: gems |
| Online: `Quiver` in `HeroState`, protocol 3; the snapshot fuzz test runs a party with a Warden leader | H | |
| Balance: `class_damage` 1.25; mid-pack damage in every act | H | `scripts/balance-bench.sh` |
| Art: PixelLab sprite + 7 animations (walk, attack, sky, cast, trap, hit, death), cloak recoloured to moss green at pack time; hawk, trap, cloud; OpenAI portrait + PixelLab background; code-drawn skill icons | S | `tools/warden_art.py`, `tools/warden_tint.py` |
| Generic `hit` / `death` animation support in `render.rs` for any hero whose art has them | S | |
| Bot: all six acts (`scripts/bot-hero.sh warden`) | H | Not played by a human yet |

## Sets, gems and jewelers (2026-10-06)

| Feature | Status | Notes |
|---|---|---|
| Set items (green): 7 hero sets + 3 shared, bonuses at 2/3/4 pieces, half of set drops from your hero's set | H S | Unit test: bonuses grow with pieces, save/load |
| Gems: 7 kinds x 5 grades, weapon/armor/jewelry bonuses; sockets on white/blue drops; gem drops (4%, bosses always) | H S | Unit tests: socket, combine, save; boss loot test |
| Jeweler in each town: join gems, cut sockets in white gear, take gems out (gold) | H S | Unit test talks to all four, joins, cuts, sets, empties |
| Art: four jeweler sprites and seven gem icons (scaled by grade) | S | `tools/jeweler_art.py`, `tools/items_art.py` |

## The Druid class (2026-10-06)

| Feature | Status | Notes |
|---|---|---|
| Mana + Decay/Bloom balance (`p.balance`), each side empowering the other; drifts to the middle | H S | Unit test |
| Poison on monsters (dps + timer), plague that spreads on death, Cycle of Rot heals | H S | Unit tests |
| 11 skills (`druid.rs`): Spore Cloud, Rat Swarm, Green Doctor, Thorn Lash, Moss Wolf, Rejuvenate, Fungal Bloom, Corpse Bloom, Cycle of Rot, Pestilence, Thorn Warden | H S | Unit tests cover every active |
| Allies: rats (timed), moss wolf (until it falls, carried between levels), Thorn Warden | H S | |
| Art: sprite + portrait (D2) + cathedral background; animations, moss wolf and Thorn Warden generating; rats code-scaled | S | |

## The Reaper class (2026-10-05)

| Feature | Status | Notes |
|---|---|---|
| Souls (`p.mana`, 10 per soul): gathered from deaths nearby (drifting wisps), 3 for bosses / ledger-marked; scythe free | H S | Unit test |
| Rune blade: 7 hunt stacks on one prey, then a triple-damage cleave | H S | Unit test |
| 11 skills (`reaper.rs`): Reaping Scythe, Spirit Lantern, Patient Archivist, Ledger Mark, Scholar Spirits, Shadow Step, Archive Chains, Hourglass, Rune Blade, Soul Harvest, Open the Ledger | H S | Unit test covers every active |
| Sixth class card (names drop to the small font when six share the row) | S | |
| Art: none yet; hooded cultist stand-in, code-drawn souls / lantern / chains / hourglass / Ledger / icons | | |

## The Berserker class (2026-10-05)

| Feature | Status | Notes |
|---|---|---|
| Rage (`p.mana`: starts empty, built by pain and kills, decays; Cleave free); pain bonus up to +40% | H S | Unit test |
| Permanent dire wolf companion (a charmed ally that follows her, re-made on each level, scales with Dire Wolf rank) | H S | Unit test: one wolf, follows across levels |
| Bleed + sunder on monsters, Executioner bonus and beheading (gore, fear), Bloodlust haste | H S | Unit tests |
| 11 skills (`berserker.rs`): Cleave, Rend, Iron Hide, Leap Slam, Dire Wolf, Bloodlust, War Cry, Whirlwind, Executioner, Hurl Axe, Berserk | H S | Unit test covers every active |
| Fifth class card | S | |
| Art: none yet (PixelLab out of generations); raider stand-in, code-drawn axe and icons | | |

## The Valkyrie class (2026-10-05)

| Feature | Status | Notes |
|---|---|---|
| Valor resource (`p.mana`: starts empty, built by spear hits and blows taken, decays out of combat, +15% at full); mead | H S | Unit test |
| Melee: attack-move into reach (mouse and pad auto-target), line / cone / circle hit tests | H | Unit test |
| Frost on monsters (slow), Frost Brand freeze, shatter on kill; raven mark | H S | Unit test |
| 11 skills (`valkyrie.rs`): Rune Spear, Rime Sweep, Northborn, Raven Strike, Glacier Leap, Frost Brand, Rune Javelin, Winter's Wrath, Einherjar, Ride of the Valkyrie, Fimbulwinter | H S | Unit test covers every active |
| Fourth class card on the create screen and the in-game chooser | S | |
| Art: none yet (PixelLab out of generations); steel-blue stand-in, code-drawn wings, raven, javelin, icons | | `tools/valkyrie_art.py` ready |

## The Inventor class (2026-10-05)

| Feature | Status | Notes |
|---|---|---|
| Heat instead of mana (`p.mana` = heat capacity left), cooling, overheat lock, vent (E/Y) + coolant, +20% damage above 70% heat; orange HUD gauge | H S | Unit test: heat, overheat, vent, cooling |
| 11 skills (`inventor.rs`): Ray Pistol, Clockwork Bomb, Tinkerer, Arc Coil, Sentry Turret, Grapple Hook, Tesla Field, Clock Spider, Overclock, Airship Strike, Steam Suit | H S | Unit test: arc chain, turret + spider damage, airship, grapple yank, suit |
| Art: portrait, sprite, walk, pistol-shot and bomb-throw animations; turret / spider / airship / bomb props; steam suit with stomp and cannon animations | S | Code-drawn icons |

## The Vampire class (2026-10-05)

| Feature | Status | Notes |
|---|---|---|
| Class select screen with portraits; `Class` in `Skills`, saved; `--vampire` / `--sorceress` | H S | Unit test: choose, save/load |
| 11 vampire skills (`vampire.rs`): Blood Lance, Rake, Thirst, Bat Swarm, Mesmerize, Mist Step, Crimson Nova, Thrall, Night Mastery, Blood Moon, Embrace | H S | Unit tests: drain, bloodless, rake, mist, bats, mesmerize, thrall, moon, embrace |
| Blood damage + life steal; bloodless monsters resist; charmed allies hunt hostile monsters | H | |
| Blood hunger: the food bar is BLOOD for her, fed only by blood damage on living foes and the free Bite (her out-of-mana attack); food and bought bread refused; bloodthirsty = starving | H | Unit test |
| Art: portrait + 8-direction sprite with walk, blood-cast and claw animations (glitchy frames fixed in pack.py) | S | Code-drawn skill icons; crimson impacts |

## Difficulties (2026-10-01)

| Feature | Status | Notes |
|---|---|---|
| Nightmare and Hell after the Ash King (Elder Maren): new layouts, monsters x3.5 / x8 life, x2 / x3.2 damage; damage per char level +7% to level 20, +3% after, more XP, higher item levels; quests and waypoints reset; hero kept; saved | H | Unit test: offer, reset, scaling, save/load. Balance untested by a human |

## Waypoints (2026-10-01)

| Feature | Status | Notes |
|---|---|---|
| Waypoint in town and on every dungeon floor (placed clear of stairs); touch to activate; step on to open the travel menu; arrive standing on the target waypoint; saved | H S | Unit test: activate, travel, re-arm, save. Bot cancels the menu |

## Music (2026-10-01)

| Feature | Status | Notes |
|---|---|---|
| 4 synthesised loops (`music.rs`): town (plucked guitar, D minor), wilds, dungeon, boss; rendered on a background thread; 2.5 s crossfades by area; N toggles | built | Unit test: loops render, levels sane. Spectrum checked; **not listened to by a human yet**. `--export-music` writes WAVs |
| Town music (2026-10-06): Kaldholm `Hearth` (6/8 folk tune, drone, fire crackle), Mournhold `Vigil` (lute lament, distant bell), the Last Escapement `Refuge` (music-box waltz); each town plays its own | built | Unit test: each town's track, and the wilds outside it |

## Art status

- Complete for the MVP: 3 characters x 8 rotations, 7 animations, 2 floor tiles, 1 wall block.
- Weaker pieces: zombie north attack and skeleton south-east / north-east attack are trimmed
  (PixelLab turned the figure or morphed the sword late in the swing); the mirrored west-facing mage
  holds the staff in the other hand.
- Spend: about 45 generations for the whole MVP (well under the ~400 budget).
- World expansion art: 12 characters, 17 props, 5 overworld tiles generated; 15 animations queued
  (`tools/world_art.py chars`), imported as they finish.

## Next ideas

- Stairs/waypoints instead of "clear the level to descend", XP and level-ups, item drops with affixes,
  more skills (Frost Nova, Charged Bolt), a town, music.
