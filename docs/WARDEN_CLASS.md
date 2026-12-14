# The Storm Warden: ninth playable class, a longbow hunter who calls the storm (2026-12-13)

**Decided with the user:**
- **Concept:** the Storm Warden (bow), picked from three concepts.
- **Portrait:** B, the centred one (`docs/warden_concept.png`). Picking it also approved the moss-green
  sprite.

## Identity

She is the **first bow hero**: a ranged physical hero who rewards standing still.
- The others kite or wade in. She plants her feet, lines up long shots and lets the storm do the rest.
- **Lightning** comes from her arrows: Storm Arrow chains, Stormcaller bolts, the hawk's dives and the Tempest.

## Focus and Steady (`p.mana`)

**Focus:**
- **Standing still:** +11 per second (Stillness adds +10% per rank).
- **Moving during a fight:** -3 per second.
- **Out of a fight:** +3 per second.
- **Arrows:** every Longbow Shot that lands gives +2.

**Steady:** after 0.5 s without moving she is Steady.
- **Effect:** +20% damage (Stillness adds +3% per rank) and +1 pierce on every arrow.
- **HUD:** the Focus globe turns silver-white and reads STEADY.
- **Other ways to be Steady:** Gale Step lands her Steady, and the Tempest keeps her Steady while it lasts.

## Skills (`warden.rs`, 11, tree "THE STORMWATCH")

| Tier | Skill | What it does |
|---|---|---|
| 1 | Longbow Shot | Free basic shot: 8-13 damage (+16% per rank), range 12. The out-of-Focus fallback. |
| 1 | Volley | A fan of 3 + rank/2 arrows (at most 8). |
| 1 | Stillness | Passive: more Focus regen while still, more Steady damage. |
| 6 | Storm Arrow | The arrow's lightning leaps to 2 + rank/3 more foes. Each hop must be within 4 tiles of the last foe hit. The first hop deals 75% damage, each later hop 85% of the one before. |
| 6 | Thunder Trap | Up to 3 traps at a time. Each arms after 0.5 s and lasts 20 s. It bursts in a 2.2-tile circle and stuns for 1 s. |
| 6 | Storm Hawk | A hawk companion for 45 s + 5 s per rank. It dives every 1.4 s and marks its prey as **hunted** for 4 s: +15% damage from her arrows. |
| 12 | Pinning Shot | Pierces every foe in its line, stuns each for 1.2 s and knocks them back. |
| 12 | Gale Step | Leaps 4.5 tiles backward and lands Steady. Cooldown: 3 s, 0.1 s less per rank. |
| 12 | Stormcaller | Passive: each landed arrow has an 8% + 1.5% per rank chance to call a sky bolt. Hawk dives also call bolts. |
| 18 | Arrow Rain | 2.5 s of arrows over a 2.6-tile circle, one hit every 0.2 s. It needs open sky in sight: the target must be in line of sight. |
| 18 | Tempest | 8 s + 0.3 s per rank. A bolt every 0.35 s strikes a foe within 7 tiles, and she stays Steady. Cooldown: 30 s. |

## Fletching: gems in the bow

A gem socketed in her weapon also changes her arrows. The effect grows with the gem's grade:

| Gem | Effect per grade |
|---|---|
| Ruby | Burns for 0.6 s |
| Sapphire | Frost (slows) |
| Topaz | +4% storm chance |
| Emerald | +1 pierce |
| Amethyst | Knockback |
| Diamond | +3% chance of a true hit (double damage, "TRUE!") |
| Skull | 0.5% life leech |

## Gear

- **Set "STORMWATCH"** (level 18):
  - Pieces:
    - Hood: armor, Focus regen.
    - Cloak: armor, life.
    - Bracers: armor, cast speed.
    - Striders: armor, run speed.
  - Bonuses:
    - 2 pieces: +30% Focus regen.
    - 3 pieces: +25% damage, +10% cast speed.
    - 4 pieces: +1 to all skills, +45 life.
- **Power "STORMBORN":** every fifth arrow that lands calls down lightning (`P_STORMBORN`).

## Balance

- **Damage multiplier:** `skills::class_damage` = 1.25.
- **Bench (`scripts/balance-bench.sh`):** her damage per second is mid-pack in every act, for example:
  - Act 2: 442.
  - Act 4: 1,293.
  - Act 6: 4,470, against 4,300-6,000 for the others.
- **Damage taken:** she takes more damage than most heroes in Acts 4 and 6, because the bench has her stand still to stay Steady. She did not die in any bench run.

## Online

- **State:** her arrows, traps, zaps, hawks and rains live in `Game::qv` (`warden::Quiver`). The Quiver is part of `HeroState`, so it is swapped and sent in snapshots like the other heroes' effects.
- **Protocol:** bumped to 3.

## Art

All art is in `D:\projects\AshenSanctum-art`.
- **Sprite and animations:** PixelLab sprite with 7 animations (walk, attack, sky, cast, trap, hit, death). Script: `tools/warden_art.py`.
- **Recolour:** the cloak came out teal, so `tools/warden_tint.py` recolours it to the portrait's moss green at pack time.
- **Effects:** the hawk (two frames), the trap and the storm cloud.
- **Portrait:** OpenAI (`gpt-image-2.6-sunburst`), with a PixelLab background.
- **Skill icons:** code-drawn (`sprites.rs::warden_icon`).
