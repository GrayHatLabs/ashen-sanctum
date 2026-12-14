# ASHEN SANCTUM

An isometric, Diablo 2-style action RPG. You are a fire sorceress descending into a
procedurally generated sanctum full of the dead. Fling fireballs, collect gold and
potions, cleanse each level and descend deeper.

Written in Rust with SDL2. Renders a 640x360 software framebuffer (640x480 on the
ANBERNIC RG35XX H), with pixel art generated with PixelLab and embedded in the binary.
Sound effects and music are synthesised in code: a plucked-guitar theme in town, wind and
drones in the wilds, bells and a heartbeat in the dungeons, drums for boss fights.

## Download

Ready-to-play builds are on the [releases page](https://github.com/GrayHatLabs/ashen-sanctum/releases/latest):
Windows (`AshenSanctum-windows.zip`), macOS on Apple Silicon or Intel (`AshenSanctum-macos.zip`), Linux x86_64
(`AshenSanctum-linux-x86_64.tar.gz`), aarch64 handhelds
with PortMaster (`AshenSanctum-handheld-aarch64.zip`) and Android (`AshenSanctum-android.apk`). Nothing else
to install: the art, music and SDL2 are built in. The libraries the game is built with, and their licences,
are listed in `THIRD_PARTY_LICENSES.txt` (in every download; regenerate it with `scripts/third_party_licenses.py`).

**Windows says "Windows protected your PC"?** That's SmartScreen: the game isn't code-signed yet, so Windows
doesn't recognise it. Click **More info**, then **Run anyway**.

**macOS says the app "can't be opened" or is from an unidentified developer?** It isn't notarised by Apple. Drag
`AshenSanctum.app` into Applications, then right-click it and choose **Open** (once). On macOS 15, open it once,
then go to System Settings > Privacy & Security and click **Open Anyway**. Saves live in
`~/Library/Application Support/ashensanctum`.

GitHub Actions builds them: `.github/workflows/ci.yml` runs the tests and the bot's self-test on every push,
and `.github/workflows/release.yml` builds every platform and publishes a release when a version tag is
pushed (`git tag v1.3.0 && git push origin v1.3.0`).

## Title screen and heroes

The game opens on the **title screen**: Play, Options (music, controls), Quit.
- **Play** opens the **character select**: up to 8 saved heroes, each with their portrait, level, class, act and difficulty.
  - Pick one to continue.
  - X / Space deletes one (it asks first).
  - **New Hero** picks a class and a name. Type one, or take a random gothic name.
  - **Hardcore** (a toggle on the name screen): one life. A hardcore hero who dies has **fallen**: they're saved
    at once and stay in the list, greyed out, as a memorial that can't be played again (delete them to free the slot).
- **A new hero** is offered a short **how-to-play guide** (the controls of your device, how to play and how to
  find your goals). The **help menu** (H / F1, or the Esc / SELECT + START menu) has it again, and topics on
  the quest log, finding your way, skills, potions and food, gear and gems, towns, side content, your class,
  dying and the endgame, saving, and the gamepad buttons.
- **In game, Esc** asks whether to quit: keep playing, back to the character select, or close the game (the hero is saved either way).
- Each hero has their own save file in `~/.local/share/ashensanctum/heroes/`. An old single save is copied in as the first hero.

## Seven heroes

A new character starts on the **class select** screen:

- **The Sorceress** burns: Fireball, Inferno, Fire Wall, Meteor, Hydra, Ash Phoenix.
- **The Vampire** drains. Her blood magic steals life with almost every hit, but the bloodless
  (skeletons, wraiths, the Wardens) can't be drained and resist it a little.
  - **Blood Lance:** a crimson bolt that heals her.
  - **Rake:** a clawed slash that steals three times the life.
  - **Thirst** (passive): life steal.
  - **Bat Swarm:** homing bats.
  - **Mesmerize:** a foe fights for her.
  - **Mist Step:** slip through enemies, untouchable for a moment.
  - **Crimson Nova.**
  - **Thrall:** raise a corpse to fight for her.
  - **Night Mastery** (passive).
  - **Blood Moon:** a field that bleeds foes and feeds her.
  - **Embrace:** bat form. Faster, screeching, and skills cost no mana.

  - **Blood hunger:** instead of food she has a red **BLOOD** bar that slowly drains. She can't eat;
    she feeds only by drawing blood. Her blood magic on living foes refills it, and out of mana she
    **bites** (a free attack that drinks deeply). Skeletons and the undead have no blood to give.
    Run it dry and she is **BLOODTHIRSTY**: she loses life and doesn't regenerate.
`--vampire` or `--sorceress` skips the class screen for a new character.

- **The Inventor** builds: a steampunk gunslinger who runs on **heat** instead of mana.
  - **Heat:** firing heats her up (the orange gauge) and it cools on its own. Fill it and she
    **overheats**: her weapons lock for 2 s and only a weak shot works.
  - **Venting:** E / Y vents steam, dumping all heat and blasting foes back. Mana potions are coolant.
  - **Running hot:** above 70% heat she hits harder.
  - **Ray Pistol:** fast aether bolts. **Clockwork Bomb:** thrown, bursts after a fuse.
    **Tinkerer** (passive).
  - **Arc Coil:** chain lightning. **Sentry Turret.** **Grapple Hook:** zip to a spot, or yank a foe to you.
  - **Tesla Field:** a shocking aura. **Clockwork Spider:** a companion. **Overclock** (passive).
  - **Airship Strike:** carpet bombing. **Steam Suit:** half damage taken, faster, skills run cold.
  - `--inventor` skips the class screen.

- **The Valkyrie** fights up close: a frost spear-warrior and the first melee hero.
  - **Valor** instead of mana: it starts empty, fills as her spear lands and as she takes blows,
    and drains away out of combat. Her skills spend it. At **full Valor** her runes blaze (+15% damage).
    Mana potions are **mead**.
  - **Melee:** click a foe (or press the pad's attack) and she walks into reach, then strikes.
  - **Frost:** her hits pile frost on foes (they slow down). With **Frost Brand**, a full load
    **freezes** a foe solid, and frozen foes she kills **shatter** into shards that hit their friends.
  - **Rune Spear:** a reaching thrust, free, builds Valor. **Rime Sweep:** a frost arc. **Northborn** (passive): toughness.
  - **Raven Strike:** her raven marks a foe to take more damage. **Glacier Leap:** her ice wings spread for a
    leap and a freezing landing. **Frost Brand** (passive): freeze and shatter.
  - **Rune Javelin:** pierces a line and flies back. **Winter's Wrath:** a full spinning sweep.
    **Einherjar:** spectral warriors fight beside her.
  - **Ride of the Valkyrie:** her warhorse charges through a line of foes. **Fimbulwinter:** a killing blizzard.
  - `--valkyrie` skips the class screen. Her own art isn't made yet (a steel-blue stand-in for now).

- **The Berserker** is a barbarian warlord with a giant two-handed axe and a **dire wolf** that never
  leaves her side. No magic.
  - **Rage** instead of mana: it starts empty and fills from **pain** (blows she takes) and **kills**, not
    from her own hits. Skills spend it; **Cleave** is free. It fades out of combat.
  - **The lower her life, the harder she hits** (up to +40%).
  - **Gore:** her axe makes foes bleed, and the **Executioner** can take a wounded foe's head, scaring its friends.
  - **Cleave:** a wide arc. **Rend:** bleeding and sundered armor. **Iron Hide** (passive): tougher below half life.
  - **Leap Slam:** a leap that knocks foes down. **Dire Wolf:** a stronger wolf, which howls foes away.
    **Bloodlust** (passive): kills heal her and quicken her axe.
  - **War Cry:** foes flee and she hits harder. **Whirlwind:** spin through them. **Executioner** (passive).
  - **Hurl Axe:** it spins through a line and comes back. **Berserk:** for a while she can't die, swings
    faster and heals with every hit, then she's spent.
  - `--berserker` skips the class screen. Her own art isn't made yet (a raider stand-in for now).

- **The Reaper** is an immortal guardian of a forbidden library, with a rune scythe, a spirit lantern
  and the Ledger of the Forgotten. Half melee, half spirit magic.
  - **Souls** instead of mana: every foe that dies near her releases a soul that drifts into her
    lantern (3 for bosses and for foes written in her Ledger). Skills spend souls; the scythe is free.
  - **The rune blade:** each hit on the same prey lights a rune; at seven the blade blazes and her
    next sweep cleaves for triple damage.
  - **Reaping Scythe**, **Spirit Lantern** (a homing spirit flame), **Patient Archivist** (passive).
  - **Ledger Mark** (a marked foe takes more and gives 3 souls), **Scholar Spirits** (ghost allies),
    **Shadow Step**.
  - **Archive Chains** (bind an area), **Hourglass** (foes crawl), **Rune Blade** (passive).
  - **Soul Harvest:** a great circle that reaps the badly wounded outright. **Open the Ledger:**
    double souls, and the dead rise as scholar spirits.
  - `--reaper` skips the class screen.

- **The Druid** is a plague summoner who keeps nature's balance. Her creatures fight while she spreads
  poison and mends her own.
  - **Decay and Bloom:** besides mana she has a balance bar. Plague skills push it toward Decay, growth skills
    (summons, healing) toward Bloom, and each side empowers the other's skills by up to +30%, so she
    plays best alternating. It drifts back to the middle.
  - **Spore Cloud**, **Rat Swarm**, **Green Doctor** (passive: stronger poison, tougher creatures).
  - **Thorn Lash** (vines bind a line of foes), **Moss Wolf** (stays until it falls, follows her between
    levels), **Rejuvenate** (heals her and her creatures).
  - **Fungal Bloom** (mushrooms burst into poison), **Corpse Bloom** (a corpse bursts and rats crawl
    out), **Cycle of Rot** (passive).
  - **Pestilence** (poisons everything around; the plague spreads when they die) and the **Thorn Warden**,
    a guardian of dead trees, roots and bone.
  - `--druid` skips the class screen.

## The story

Ash falls on the village of Hollowmere. Beneath the Ashen Sanctum sleeps the Ash King, a
fallen archmage who tried to burn away death itself. Three Wardens gave their lives to seal him,
but their tombs have been defiled and the Wardens walk again. Elder Maren asks you to slay them,
take back their Seals, unseal the Sanctum and end the Ash King.

## The world

- **Hollowmere** (the starting town) is safe: no monsters, no hunger. Talk to everyone:
  - **Elder Maren** (by the campfire): the story and your quests. A **!** means she has news.
  - **Gerta** (market stall): healing and mana potions, bread and roasts for gold, and gear
    ("SHOW ME YOUR GEAR"): her shelf restocks each time you come back from a dungeon.
  - **Brother Aldric**: heals you fully whenever you talk to him.
  - **Captain Rolf** and the villagers: hints.
- **The wilds**, D2 style: eight outdoor areas you walk between (a road runs off the edge of one map
  into the next; plan in `docs/AREAS_PLAN.md`). North from Hollowmere: **the Ashlands** (the Charnel
  Well), **the Barrow Fields** (the Bone Crypt), **the Rotwood** (the Rotting Warrens), **the Cinder
  Hills** (the Hexed Catacombs), **the Cinder Waste** and **the Ashen Steppe** (the Ashen Sanctum and the
  pass north to Act 2). Two side branches: **Shepherd's Vale** off the Ashlands and **Skrat's Gulch** off
  the Barrow Fields. Forests, roads, roaming wolves, goblins and undead, wild food. Acts 2-6 are built
  the same way: each town map, then five areas on the road and a side branch (`docs/AREAS_PLAN.md`).
- **Four dungeons**, each with its own look, floors joined by stairs, and a boss at the bottom:
  1. **The Bone Crypt** (the Barrow Fields, 2 floors): the **Bone Warden** raises skeletons.
  2. **The Rotting Warrens** (the Rotwood, 2 floors): the **Plague Warden** spits poison pools.
  3. **The Hexed Catacombs** (the Cinder Hills, 3 floors): the **Hex Warden** fires bolt volleys and blinks away.
  4. **The Ashen Sanctum** (the Ashen Steppe, 3 floors, sealed until you have all three Seals): the **Ash King**.
- **Waypoints** (D2 style): a rune circle in Hollowmere, in every area (by the road in) and near the start
  of every dungeon floor. Step on one to activate it; stepping onto any waypoint lets you travel to this
  act's waypoints and the other acts' towns.
- Each Warden drops a **Seal** (more life, mana and fireball power) and opens a portal home.
  Levels remember what you killed. If you die, you wake in Hollowmere and lose 10% of your gold.

## How to play

- **Fireball** costs 5 mana. It explodes on impact, splashes nearby foes and sets them burning.
- **Ember Bolt**: when you're out of mana the same button fires a free, weaker bolt (single target, no burn).
- **Run / walk** (R or pad B), like D2: running is fast but drains the yellow **stamina** bar, which refills while you walk or stand. Run it dry and you're tired (walk only) until it recovers.
- **Food**: the food bar slowly empties, faster while running. When it's empty you're **starving**: you lose life, don't regenerate it, and stamina refills slowly. Apples, bread and roasts lie around and drop from monsters (walk over them to eat), and Gerta sells them.
- **Experience**: kills level you up (more life, mana and damage) and give a **skill point**; each
  Warden's Seal gives another. Spend them in the **skill tree** (K / L2):
  - **Fireball**: exploding bolt that sets foes burning.
  - **Inferno**: hold to breathe a cone of flame (drains mana while held).
  - **Warmth** (passive): faster mana regeneration.
  - **Fire Nova** (char level 6, needs Inferno): a ring of fire that burns and hurls back everything nearby.
  - **Fire Wall** (char level 6, needs Fireball): a line of flames across the target spot that burns anything in it.
  - **Blaze** (char level 6, needs Warmth): for a while you leave burning ground behind you as you move.
  - **Combust** (char level 12, needs Fire Wall): every burning foe in sight explodes; the longer it has
    burned, the bigger the blast (Fire Wall ranks make it stronger).
  - **Meteor** (char level 12, needs Fire Nova): a shadow marks the spot, then a meteor crashes down and
    leaves the ground burning (Meteor ranks also boost Fireball).
  - **Fire Mastery** (char level 12, passive, needs Blaze): all fire hits harder and burns longer; lengthens Blaze.
  - **Hydra** (char level 18, needs Combust, 12 s cooldown): a fire hydra spits fireballs at nearby foes for 10 s.
  - **Ash Phoenix** (char level 18, needs Meteor, 30 s cooldown): fiery wings; you move faster and skills
    cost no mana, then you explode in flame.
  Out of mana, any skill fires the free Ember Bolt. Brother Aldric resets your skills for gold.
- **Equipment** (D2 style): about one monster in ten drops gear. Walk over it to pick it up.
  - Nine slots: staff, helm, armor, gloves, boots, belt, two rings and an amulet. You start with a gnarled staff.
  - **White** items are plain, **blue** (magic) have 1-2 random stats, **yellow** (rare) 3-5, and
    **gold** (unique) are fixed, named items. Each Warden and the Ash King drops its own unique.
  - Stats: life, mana, fire damage, armor (less damage taken), life / mana regeneration, faster cast
    rate, faster run/walk, slower stamina drain, slower hunger, + to fire skills, extra gold, better
    chance of magic items, life / mana after each kill. Deeper areas drop better gear; some items
    need a character level.
  - Open the **inventory** with I, START or the BAG button. Wear / take off with Enter / A (or click
    the item twice). X or right click drops an item, or sells it in Hollowmere.
  - In Hollowmere the inventory also shows your **stash** (30 slots, saved): Y / E moves an item
    between your bag and the stash.
  - **Set items** (green): one set per hero and three shared sets, 3-4 pieces each. Wearing more
    pieces of a set adds bonuses. Half of the set items you find are from your own hero's set.
  - **Gems** (D2 style): ruby, sapphire, topaz, emerald, amethyst, diamond and skull, from chipped to
    perfect. A gem gives something different in a weapon, armor or jewelry. Some white and blue gear
    has sockets: choose a gem (Enter / A), then the item.
  - In **the Clockwork Dominion** (Act 4), brass **stop-clocks** stand in the fields and works: walk into one to
    slow every foe around it for 8 seconds. **Law zones** (glowing brass circles) decree how foes inside
    may be hurt: only close blows, only blows from afar, or only while they stand still.
  - Act 4's **Ordinal squads** march in ranks behind their marshal, halting on the beat to fire
    together behind a shield wall. Kill the marshal and the squad breaks. **Clockwork crows** come in
    flocks that circle you.
  - **Crates, barrels and urns** (a set per act: coffins and bone urns in the Mistwood, brass crates and
    oil drums in the Clockwork Dominion) stand in dungeons and by dungeon entrances. Any hit smashes them; some hold gold,
    potions, food, and now and then a gem or an item.
  - A **jeweler** in every town joins three alike gems into a better one, cuts sockets in plain
    white gear, and takes gems back out unharmed, all for gold. See [docs/ITEMS_SETS_GEMS.md](docs/ITEMS_SETS_GEMS.md).
- **Monsters**: zombies are slow and hit hard, skeletons are fast and fragile, wolves hunt in fast
  packs, goblins panic and flee when one of their own dies, and skeleton archers keep their distance.
  **Champion packs** (blue names, tinted blue) are tougher, with one modifier; **elites** (gold
  names) lead minions and have two: fast, strong, stone skin, vampiric (heals by hitting you), mana
  burn, or fire enchanted (bursts into flame when it dies: step away). They drop more and better gear.
  Bosses telegraph their big attacks with markers on the floor: step out of them.

## Act 2: the Frostmarch

Killing the Ash King opens the **mountain pass** north of Hollowmere. Beyond it lies the
**Frostmarch**: snowfields, snowy pine forests, a frozen lake and the frontier town of **Kaldholm**.

- **Captain Brenna** (story), **Old Sigurd** (fur trader: potions, food and gear) and **Mother Ylva**
  (seer: heals and resets skills).
- **Vorthrax the Rime Wyrm**, an ancient white dragon, has woken under the glacier. Her three Frost
  Heralds hold the **Frost Runes** that unseal her lair:
  - **The Frozen Mines** (west): the **Frost Giant Overseer** slams the ground and hurls ice boulders.
  - **The Howling Caves** (northeast): the **Yeti Matriarch** shakes icicles from the roof and calls her brood.
  - **The Rime Temple** (northwest): the **Rime Witch** fires ice-bolt volleys, freezes the floor and blinks away.
  - **The Glacier's Heart** (far north, needs all three runes): the dragon herself. Frost breath, icicles,
    and she enrages at half life.
- **Monsters**: winter wolves, northern raiders, yetis, ice trolls (they regenerate unless burning) and
  ice wraiths (ice bolts).
- **The cold**: frost attacks **chill** you (slower moving and casting). Creatures of the cold take 25%
  more fire damage.

## Act 3: the Mistwood

Slaying the Rime Wyrm lifts the mist on the **road east** out of Kaldholm. Beyond it lies the
**Mistwood**, a Ravenloft-style haunted forest of blue-grey earth, glowing green moss, twisted trees
and graveyards, with the walled village of **Mournhold** and the dark spires of Castle Vardak above it.

- **Abelard the Hunter** (story), **Widow Kasia** (shop) and **Father Lucian** (heals and resets skills).
- **Count Vardak** rules from his castle. His three heralds, the skeleton lords, hold the **Blood Sigils**
  that open the castle gate:
  - **The Sunken Chapel**: **Lord Ossric, the Bone Baron**.
  - **The Gallows Catacombs**: **Duchess Grimhilde**, a necromancer who hurls green soulfire.
  - **The Barrow of Knights**: **Sir Malgrave, the Death Knight**.
  - **Castle Vardak** (needs all three sigils): the Count himself. He duels with blood-bolt fans and
    bats, turns to **mist** (untouchable, reappearing beside you while wolves answer his call), and at
    the end becomes a **giant bat**.
- **Monsters**: ghouls, werewolves (they regenerate), banshees, will-o'-wisps, cultists and vampire bats.
- Fog banks and drifting wisp-lights over the forest; a haunted waltz in the woods, an organ in the crypts.

## Act 4: the Clockwork Dominion

When Count Vardak falls, a ring of brass **gears** behind his castle starts to turn. Through it lies
**The Clockwork Dominion**: the Grinding Fields, an island of sooty brass plates over the void,
with gear towers, boilers and steam vents, and the refuge town of **the Last Escapement**, where clockwork
servants who grew souls hide from their maker.

- **Tally** (story), **Madame Vesper** (tinkerer shop) and **Brother Piston** (heals and resets skills).
- **The Clockmaker** wound the Ash King, the Wyrm and the Count. His great clock is locked with three
  **Winding Keys**, held by his heralds:
  - **The Foundry of Souls**: **the Forgemother** pours slag pools and rebuilds her fallen automatons.
  - **The Choir Engine**: **the Cantor**, an organ on spider legs, fires rings of sound with a turning gap to dodge through.
  - **The Archive of Gears**: **the Archivist** "files" you elsewhere and summons records of old bosses.
  - **The Heart of the Clock** (needs all three keys): **the Clockmaker**. He throws spirals of clock-hand
    blades and **rewinds** you to where you stood three seconds ago. Below half life he climbs into his great
    engine and swings pendulum slams across the arena.
- **Monsters**: brass scarabs (clockwork beetles that swarm), inquisitor automatons (steam censers), gearwraiths (they phase out), spring-heeled
  jacks (leap in), boiler brutes (they explode when they fall) and the **Ordinals**: squads of floating clockwork
  shapes (cubits, prisms and a marshal) that march in step. Kill the marshal and the squad falls into disorder.
- Drifting steam and brass sparks; a ticking harpsichord outside, an engine's clangour in the works.

## Act 7: the Churning Chaos

Ending Solanthos takes the lid off the world. A crack opens in the Zenith's floor (Act 6, area 5), down into
**the Churn**: a realm of raw chaos, where the ground is a patchwork of every world the ash fell on, and
nothing holds its shape unless a mind holds it still. Start a test hero there with `--act7`.
- **Stillhold**, a monastery that floats in the Churn: **Abbot Quiet** (who never speaks aloud), **Sister
  Ferro** (chaos-steel, potions, food), **Brother Hush** (heals and resets skills) and **the Cutter** (gems).
- **Six areas:** the Breach, the Drift of Worlds (chunks of every act stitched together), the Elemental
  Tangle (lava, ice and water), the Spawning Mire, the Shattered Monastery and the Eye of the Churn.
- **Chaos surges:** every 40-60 seconds the Churn shudders (the screen pulses violet), then patches of land
  around you reshape: walls melt and rise, the ground turns to lava, ice or water. The roads between the ways
  in and out never close, and the ground under your feet never changes.
- **Anchor stones:** touch one and it lights; the land within ten tiles of it never shifts again.
- **Stillness:** a meter that fills while you stand still (faster by a lit anchor). Full when a surge comes,
  it's spent and the surge passes you by.
- **The ground:** lava burns, ice and water chill.
- **Monsters:** chaos toads in four colours (red ones leap and slam, blue ones spit frost, green ones take
  your shape, grey ones are champions), the Unmade (two monsters half fused), chaos knights, riftmaws (mouths
  in the ground that swallow you and spit you out elsewhere) and chaos matter (it splits as it dies). A surge
  can recolour a toad and reroll a champion's powers.
- **The three heralds** hold the **Anchor Keys**:
  - **The Unfinished Cathedral** (the Breach), whose floors surge like the land outside: **the Architect of
    Nothing** raises walls around you and throws bricks.
  - **The Toad King's Warren** (the Spawning Mire): **Grumbleguts the Many-Hued** turns red (leaps), then blue
    (frost), then green (breeds toads) as it weakens.
  - **The Hall of Mirrors** (the Shattered Monastery): **the Mirror Abbot** fights with your own class's
    attacks, and sends copies of you out of the glass.
- **Abbot Quiet's story:** bring him the three keys and **the Unshaped Throne** opens, in the Eye of the
  Churn. There waits **Ylgrath the Unshaped**, chaos given a will. He wears the old act bosses' shapes one
  after another (the Ash King, the Rime Wyrm, Count Vardak, the Clockmaker, the Leviathan, Solanthos) and
  fights as each, then a storm of his own near the end.
- **He can't truly die** unless you carry **the Stillpoint**. Beat him without it and he flees with a gloat
  (a fair reward, no unique) and his throne seals; the Stillpoint waits, guarded, at the heart of the
  Clockmaker's clock back in the Dominion. With it, he dies for good: his unique, and the true ending.
- **Off the path:** the **Probability Vault** (every coffer is a gamble, some bite) and its **Dice-Saint**, who
  rolls a die for each attack; four side quests (the Dice-Saint, Abbot Quiet's three lost words, the version
  of you that went wrong, and chaos ore from the anchor stones); three named toads, a chaos-knight commander,
  a riftmaw queen; **Chaos Roulette** (a wheel of blessings, curses and jackpots), **the Wandering Room**
  (catch it before it drifts away), **Gravity Wells** that bend every bolt and arrow, and the **Echo** of one
  old act boss, somewhere in the Churn. The music changes key with every surge.

## Nightmare and Hell

Like Diablo 2, beating the game (Ylgrath, at the end of Act 7) opens **Nightmare**, then **Hell**: talk to
Abbot Quiet. The
world is rebuilt with much tougher monsters and richer drops, and the quests start over, while
your character, skills and gear carry on.

## Off the beaten path

Optional content, worth leaving the road for (plan: `docs/SIDE_CONTENT_PLAN.md`; Act 1 so far):
- **Shrines** on overlands, dungeon floors and in the rifts. Walk up to one for a 90-second blessing
  (armor, combat, mana, experience, skill, haste) or an instant gift (a refill, a gem). It goes dark
  once used.
- **Super uniques**: named monsters with their own powers, gang, line and loot (a rare, a lore page and
  sometimes their own unique): Skrat One-Ear, Old Bonejaw and the Hollow Shepherd in Act 1.
- **Side quests** from the townsfolk, with D2-style rewards (a skill point, permanent life, a rare item),
  earned again on each difficulty. Act 1: Brother Aldric's *The Well Runs Red*, Gerta's *Caravan*
  and a farmer's *Hollow Shepherd*.
- **The Charnel Well**, Act 1's optional dungeon in the Ashlands, and the Well-Witch at its bottom.
- **The Ember Wyrm** (Act 1): Vaurath, a great fire dragon, sleeps on a hoard of gold in a cave in
  **Emberpeak Pass** (north off the Cinder Hills). It's a heist, not a fight: gold goes into a **hoard
  sack** that slows you and is only yours once you're out; walk, don't run, don't cast, and watch the
  noise meter. Wake it and run. Captain Rolf dares you to bring back 500 gold. (Killing it is possible,
  for a far stronger hero.)
- **Random errands**: every area rolls a task of its own, different each playthrough (each hero, each
  difficulty): a bounty on a named champion, a cull, a captive to free, herbs to gather, a lost heirloom,
  a bone totem raising the dead, a ward stone to hold against three waves, or a treasure map and an X to
  dig at. Some are timed; some pay double. They pay out on the spot.
- **Events** out in the wilds: ambushes, a fleeing gold-thief with its hoard, fallen adventurers.
- **Set pieces** (built so far: Acts 1 and 2):
  - **Act 1:** the **Burning Barn** in the Barrow Fields (save three villagers before the roof falls); the
    **Goblin Market** in Skrat's Gulch (a neutral camp trading stolen goods, until you attack it);
    **ash storms** that dim the light and bring ash elementals.
  - **Act 2:** **thin ice** on the White Waste (it cracks under fighting and heavy feet; you can fall
    in, monsters drown); **Jarl Hrogar's longhall** in the Raiders' Fjord (duel him, or steal his war
    horn); the **frozen merchant** in the Rime Woods (thaw him and he sells rare goods once); a lost
    **yeti cub** in the Howling Tundra (lead it home and the yetis leave you be).
  - Out in the wilds, Enter / confirm talks to whoever is close.
  - **Act 3:**
    - the **Bog Witch** (the Witch's Bog): three pacts, each with a price, for good;
    - the **Wolf Moon**: werewolf packs, double pelt bounty;
    - the **Hollow Manor** (the Hollow Wood): find Lady Elspeth's three keepsakes to lay her ghost to rest;
    - **Vardak's Brides**: three of them, hidden in different areas each playthrough; all three before the Count
      and he loses his wedding band;
    - the **Wailing Shade**: it haunts you through the Mistwood, flees when wounded, and can only be put to rest at
      its tomb, in a random area.
- **Act 3's side content:**
  - **The Gravedigger's Cellar**, the optional dungeon in the Blighted Fields.
  - **Side quests:** Kasia's A Husband's Grave (+life), Father Lucian's Bells of Mournhold (ring three bells, for
    a skill point) and Abelard's Pale Huntsman (his charm).
  - **Super uniques:** the Pale Huntsman, Sister Mournwail and Blackmoor the Gibbet-Hanged.
  - **Lore:** five pages.
  - **Act 4:**
    - the **Broken Automaton**: five gears in the Dominion's areas rebuild a brass knight that fights at your side
      for the act;
    - the **Unlawful Court** (the Piston Flats): fight, bribe or argue; a writ frees you from the laws;
    - the **Scrapyard Lottery**: smash scrap heaps for loot, or a junk golem;
    - the **Timeless Vault** (the Archive Stacks): it opens only while its clock is stopped.
  - **Act 5:**
    - **Low Tide Treasure**: chests out on the tide flats of each area, reachable only at low tide;
    - the **Siren's Song** (the Sunken Galleon): a choir of three sirens drags you toward a whirlpool every few
      seconds until all three are silenced;
    - the **Kraken's Arm** (the Bone Reef): a great tentacle that pulls you in and slams the reef;
    - **Message in a Bottle**: three bottles, each naming the next area, lead to Captain Salt's buried cache
      (a red X on the ground and the map).
  - **Act 6:**
    - **Island Hopping** (the Drifting Isles and the Halo Isles): stepping stones over the sky to a
      sky-pirate's strongbox. Each one crumbles a moment after you step on it and grows back a few seconds
      later;
    - **Storm Chase** (the Stormfields): carry the storm relic into the roaming storm clouds to charge it (they
      zap you), then set it back on its pedestal;
    - **Fallen Star**: a crater in a different area every playthrough, star-spawn around it, three lumps of
      star-metal to break open;
    - **The Last Choir**: find three lost singers in three areas, and a sanctum of light opens in the Halo
      Isles, held by three guardians.
- **Act 6's side content:**
  - **The Fallen Observatory**, the optional dungeon in the Drifting Isles, with the Astronomer.
  - **Side quests:** Sister Aurel's Star Chart (a skill point), Bram's Lost Cargo (a rare and gold) and
    Seraphine's Weeping Seraph (three tears, for a unique ring).
  - **Super uniques:** Choirmaster Ezekar, Stormwing and Sabine the Halo-Knight.
  - **Lore:** five pages.
- **Act 5's side content:**
  - **The Pearl Grotto**, the optional dungeon in the Kelp Shallows, open only at low tide, with Old Barnacle.
  - **Side quests:** Nessa's Black Pearl (a skill point), Ysolde's Ghosts of the Sovereign (+life) and Brother
    Coral's Siren's Price (a ward).
  - **Super uniques:** Bosun Krake, Lirael and Maw, plus Ysolde's three drowned crewmen and the siren choir.
  - **Lore:** five pages.
- **Act 4's side content:**
  - **The Scrapheap Labyrinth**, with the Junk Golem, who rebuilds itself twice.
  - **Side quests:** Brother Piston's Oil for the Saint, Tally's Count and Vesper's Grand Inquisitor.
  - **Super uniques:** Mainspring, Grand Inquisitor Halvane and Tick-Tock Jack.
  - **Lore:** five pages.
- **Act 2's side content:**
  - **The Icebound Longship**, the optional dungeon in the Raiders' Fjord, with Hrolf Ice-Beard.
  - **Side quests:** Sigurd's Axe (a socket), Brenna's Lost Patrol (thaw three frozen scouts, for a ward)
    and Ylva's Frozen Bride (a respec).
  - **Super uniques:** Grimfang the White, the Frozen Bride and Jarl Hrogar.
  - **Lore:** five pages.
- **Every act** (`src/extras.rs`):
  - **The bestiary**: every kind of monster you slay is counted (on the map, right). At 50, 250 and 1000
    kills: +4% damage against that kind per tier, and +10% experience from it at the last.
  - **A rival adventurer** turns up in town now and then (from about 20 minutes of play) with a challenge.
    Accept and they wait for you in one of the act's areas, fighting like a hero of their class. Beat them
    and they leave, paying their own unique the first time only; the next rival comes about an hour of play
    later. If they beat you, they take a tenth of your gold.
  - **Merchant caravans** camp by the road in the areas now and then (from level 5), selling rares at a
    markup. Sometimes raiders are attacking as you arrive: drive them off and prices drop by a third.
  - **The arena**: the Arena Master in every town opens a challenge for each act you've reached: five waves,
    then the arena's champion, against the clock. Your first clear on each difficulty pays a rare; the five
    best times per arena go on a board shared by all your heroes.
- **Lore pages**, five per act; all five give +5% experience in that act. The map (Tab / M) shows the
  **journal**: pages, side quests, super uniques and shrines.

## Potions and food

- Potions go in your **potion belt**: 6 potions to start (healing and mana together). With the belt full, spare
  potions go in your bag (and merchants sell them into it); pick one there and press Enter / A to move it to the
  belt when there's room (or drink it, if the belt is still full).
- Food goes in your **food bag** (3 meals to start). You eat when you choose: **G**, or **hold SELECT** on a
  pad; it picks the meal that best fills you up. With the bag full and you hungry, food is eaten where it lies.
- **The Vampire** keeps a **blood vial** instead: blood she drinks past sated goes in it (40 to start), and she
  drinks from it when she chooses (G / hold SELECT).
- Six side quests make them bigger (belt up to 16 potions, bag up to 12 meals, vial up to 160 blood): Gerta's
  Caravan, the Pale Huntsman and Ghosts of the Sovereign (the belt); the Lost Patrol, Tally's Count and Bram's
  Lost Cargo (the bag, or the vial).

## Playing online

**Play Online** on the title screen: one player **hosts**, up to seven friends **join** (eight heroes). Everyone
plays in the host's world; monsters scale with the party like Players 1-8.
- **Host:** pick a port (4747) and an optional password, then your hero. Friends need your address and, from
  outside your home network, the port opened on your router. The screen shows your **host key**.
- **Join:** type the host's address (`192.168.1.20`, `host.example.com`, or `host:port`) and password, then pick
  your hero. The first time, the host's key is shown: join only if it matches what your friend's screen says.
  A host whose key later changes is refused.
- Your hero keeps the levels, gold, gear and skills it earns in someone else's game; your own quests and
  waypoints stay yours (your save is backed up to `.bak` before it's updated). **Esc** leaves.
- Joiners talk to people, trade, use the jeweler and take on side quests; the host leads the party (waypoints,
  rifts and arenas are the host's to take, and everyone goes).
- **Enter** opens a chat line (Enter sends, Esc cancels); the last few lines show above the bar.
- Each player gets **their own loot**; experience from kills nearby is shared. No PvP. Hardcore heroes play only
  in hardcore games.
- Command line: `--host [port]`, `--join ADDRESS`, `--password WORD`, `--trust` (trust a new host's key).

**Login server:** **Play Online**, then **Use a Server**:
1. Type the server's address and check its key.
2. Log in, or register (with an invite code if the server asks).
3. Make heroes that live on the server, then create or join a game from the list.

The server runs every game, so nobody needs to open a port except whoever runs the server. Run your own with Docker: [docker/README.md](docker/README.md).

**Security:** TLS 1.3 only (rustls), the host's key pinned on first use, an optional game password (checked in
constant time, five wrong tries lock an address out for a minute), connection and rate limits, and the host checks
every input and action a joiner sends. Details in [docs/ONLINE_PLAN.md](docs/ONLINE_PLAN.md).

## Players 1-8

Like Diablo II's `/players 8`: **Options** (or the in-game help menu) sets how many heroes the game acts as if it
has. Each one past the first gives monsters **+50% life**, adds **more monsters to each pack**, and gives
**+35% experience**, **+12% drop chance** and more gold. It applies from the next area you enter. The bot survey
takes it too: `PLAYERS=8 bash scripts/balance-runs.sh`.

## Water and lava

The wild places have pools: ponds in the Ashlands, murky water in the Mistwood and the crypts, lava in the
Ashen Sanctum, the catacombs and the foundries, and both in the Churn. You can't wade in, but arrows, spells
and thrown weapons fly straight across (and so do the monsters' shots). Lava lights the dark around it.

## Getting around and loot

- A road off an area ends in a glowing **gate** named for where it leads: walk into it (anywhere past it toward
  the edge works too). A **minimap** sits at the top right (Options or Help to turn it off).
- **Town portal scrolls** (40 gold at any merchant) open a portal to town where you stand; the portal in town
  takes you back to the same spot. Any town portal, a boss's too, leaves one in town to return through.
- Pick an item in the bag and it shows **what wearing it would change**, stat by stat (set bonuses counted).
- Gold is scooped up from a couple of steps away. The pad **rumbles** on hits and big blows (Options / Help).
- **Event notices**: an ambush, the dark, a surge... a banner says what's happening and what to do.

## Controls

| Action | Mouse + keyboard | Gamepad / handheld |
|---|---|---|
| Move | Hold left click on the floor, or WASD / arrows | Left stick / D-pad |
| Primary skill (L slot) | Left click a monster, Shift + left click, F | A, RT or the right stick (auto-aims at the nearest foe) |
| Secondary skill (R slot) | Right click, Space | X |
| Pick the secondary skill | 1-4 | R1 (cycles) |
| Skill tree | K, or click the skill slots / the + button | L2 or R3 (right stick click) |
| Inventory | I, or click BAG | START |
| Run / walk toggle | R | L3 (left stick click) |
| Back (close the bag, map, a conversation) | Esc | B |
| Health potion | Q or 1 | L1 |
| Talk to someone | Left click them, or F / Space next to them | A next to them |
| Choose in a conversation | Up / Down + Enter, or click | D-pad + A |
| Map | Tab or M | SELECT |
| Mana potion | E or 2 | Y |
| Eat from the food bag (the Vampire: drink from the blood vial) | G | Hold SELECT |
| Read a town portal scroll | T, or Enter on it in the bag | A on it in the bag |
| Show every item on the ground | Hold Alt | |
| Sort the bag (with the bag open) | the SORT button | R1 |
| Help (topics, and the gamepad buttons) | H or F1 | SELECT + START, then HELP |
| Music on / off | N | |
| Continue after death / the ending | Enter | START |
| Close menu / quit | Esc (closes a conversation or the map first, then asks whether to quit) | SELECT + START (asks first) |

Every gamepad button except START, SELECT and the D-pad can be given another action (or none) in **HELP >
GAMEPAD BUTTONS**; the layout is saved (`controls.txt` in the save folder).

## Level editor

Every map in all seven acts (each overland with its town, and every dungeon floor) can be hand-made in
the browser level editor:

```powershell
D:\projects\AshenSanctum\scripts\level-editor.ps1
```

Click **Open levels folder**, pick `D:\projects\AshenSanctum\levels`, choose a map (exported
starting points are in `levels/generated/`), edit, **Save**. The game uses `levels/<name>.json`
instead of the generated map. Test with `--level <name>`. Details: `docs/LEVEL_FORMAT.md`.

**Prefabs** are hand-made rooms the game mixes into its random dungeons, rolled fresh each time
(monster packs, champions, elites, shrines, loot). Draw them in the editor's **Prefab mode**:

```powershell
D:\projects\AshenSanctum\scripts\level-editor.ps1 -Prefab
```

Click **Open prefabs folder**, pick `D:\projects\AshenSanctum\prefabs`, draw, check it **Every way
round** and **In a map**, **Save**. Test with `--prefab <name>` (it goes in every room it fits and you
start beside one), or get a picture without playing: `--prefab <name> --snapshot <dir>`. Details:
`docs/PREFABS_PLAN.md`.

## Saving

Your character saves automatically (whenever you reach the overworld, after boss kills and
when you quit) to `~/.local/share/ashensanctum/save.txt`. Like Diablo 2, your hero, gold,
potions and quest progress carry over, while the monsters and loot are fresh each time you
start the game. Start a brand-new character with `--new`. Your gear and bag are saved too.

To listen to the music outside the game: `--export-music music` writes the loops as WAV files.

To try a later act straight away, `--act3` (level 26 in Mournhold) or `--act4` (level 34 in the Last
Escapement) work like `--act2`, each with its own save file. `--act2` starts a ready-made level 18 sorceress in Kaldholm (Act 1
done, skill points to spend, a full set of gear). It has its own save file (`save_act2.txt`), so your
real character is untouched; `--act2 --new` starts it over.

For testing, `--cheats` turns on F9 (gain a character level) and F10 (drop loot at your feet).

## Building

Builds run in WSL Ubuntu:

```bash
scripts/dev-build.sh run          # desktop build + play (WSLg window)
scripts/dev-build.sh run --tall   # the handheld's 640x480 view on desktop
scripts/test.sh                   # unit tests, 6-minute bot self-test, snapshot frames
scripts/build-handheld.sh         # dist/AshenSanctum-aarch64.zip for PortMaster
scripts/build-windows.sh          # dist/AshenSanctum-windows/AshenSanctum.exe (+ .zip): standalone, no DLLs
```

The Windows build runs on any Windows PC without WSL: copy the `AshenSanctum-windows` folder (or unzip
`AshenSanctum-windows.zip`) anywhere and double-click `AshenSanctum.exe`. It saves heroes in
`%APPDATA%shensanctum`. It needs `cmake`, `mingw-w64` and `rustup target add x86_64-pc-windows-gnu`
in WSL to build.

The handheld build: copy the contents of `AshenSanctum-aarch64.zip` (the `ports` folder) onto the
handheld's SD card and start Ashen Sanctum from PortMaster.

From Windows PowerShell: `wsl -d Ubuntu -e bash scripts/dev-build.sh run`.

## Art

Generated art lives in `D:\projects\AshenSanctum-art`. After generating, run
`python tools/pack.py` there, then `python scripts/import_art.py` here and rebuild.

## Android (RG477V, AYN Odin 2 on stock Android)

One-time setup in WSL: `scripts/setup-android.sh` (JDK 17, Android SDK + NDK, Rust's Android targets, cargo-ndk).
Then `scripts/build-android.sh` writes `dist/AshenSanctum.apk` (sideload it). `scripts/android-emulator-test.sh`
runs it in a headless emulator and saves screenshots to `dist/`.

## License

Ashen Sanctum is free to share. The code is under the **MIT licence** ([LICENSE](LICENSE)); the art, levels,
music and writing are under **Creative Commons BY-NC 4.0** ([LICENSE-ASSETS](LICENSE-ASSETS)): share it, change
it, give it away, credit GrayHatLabs, but don't sell it. The libraries it's built with keep their own licences
([THIRD_PARTY_LICENSES.txt](THIRD_PARTY_LICENSES.txt)).
