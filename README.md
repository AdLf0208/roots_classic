# Roots Classic for Horizon — slice 26 (the poisonous potato staff component)

A clean-room Rust port of **Roots Classic 1.21.1-1.5.10**
(`Lothrazar/RootsClassic`, MIT) for Horizon at **`7ec3f5b46c2cd06bff377e8080bffef3e7edff19`**
with horizon-mixins `e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, mod API `0.2`.

The first slice is **the herbs and their first uses**: the three herbs
(`flare_orchid`, `midnight_bloom`, `radiant_daisy`) as placeable plants, the
forage table that hides `old_root` in short grass, `verdant_sprig` in a grown
crop, `infernal_bulb` in ripe nether wart, `dragons_eye` in a chorus flower and
one of the five berries in leaves — at the jar's own configurable `1/N`
chances — plus the five berries and the materials as food with the jar's exact
nutrition, saturation and eaten effects, and the recipes that use them (rooty
stew, fruit salad, healing poultice, the pestle).

Slice 2 makes the herbs survival-obtainable: **Growth Powder** (dirt becomes
grass, a young crop grows, one powder per change) and **Mutating Powder**, the
jar's three mutations — a blue orchid in the Nether, ringed by netherrack and
under Fire Resistance, becomes a flare orchid (and the player burns); a poppy in
The End, above obsidian and under Slowness, becomes a midnight bloom (and the
player's `skipTicks` is set to 200); an oxeye daisy in the Overworld at noon,
under Night Vision, becomes a radiant daisy (and the player is blinded). Both
powders are crafted from the jar's own recipes.

Slice 3 adds the **Bark Knife** and the six barks: right-click a log or wood
block with the knife and it drops that species' bark, wears one point, and with
`barkKnifeBlockStripChance` (config, default 0.3) turns the block into its
stripped variant keeping the log's axis. The knife breaks at its 64th wear.

Slice 4 adds the **Mortar** and the **Pestle**: eight one-item slots and the
jar's 22 component recipes, ground into a spell powder that carries its effect
and the modifiers a root and the tuning dusts give it.

Slice 5 adds the **Altar**, the **standing stones** and the **Brazier**: a
ritual starts from the altar's three ingredients, the stones of its pattern and
the braziers' incenses, runs 200 ticks and fires its effect (crafting, grow,
summoning, rain, life drain, sacrifice, time shift); 26 of the jar's 46 ritual
recipes are carried, and the ten stones (five with their auras) and the brazier
are in.

Slice 6 proves the **summoning** family in game: the chicken ritual on the
level-1 pattern with its two braziers summons a chicken at the altar, and the
altar's brazier read now matches the jar (an empty, still-burning brazier no
longer blocks the next ritual; every held incense counts, lit or not).

Slice 7 proves the **rain** family in game: `cause_rain` (one incense) turns the
weather to rain and `banish_rain` (two) turns it back, read from the game's own
weather state before and after the ritual's 200 ticks; an altar without its
incense starts nothing and keeps its items. The rain write is one tested rule
(`rain_target`), and a started rain keeps a 6000-tick timer instead of the
level's own.

Slice 8 proves the **sacrifice** family in game: on the level-2 pattern with
`flint`, `iron_sword` and `bone` in the altar and `blaze_powder` +
`dark_oak_bark` in two braziers, the ritual takes a cow in its 5x5x5 box from 10
health to 0 and drops one of the jar's nineteen potential drops; the same altar
without its incense starts nothing, leaves the cow untouched and drops nothing.
The drop table (the jar's nineteen, the lily pad included), the 60-health hit and
the box are pure rules with tests.

Slice 9 proves the **life drain** family in game: the level-0 ritual (blaze
powder + bone in the altar; wooden sword, wooden axe, dark oak bark and birch
bark as incense) hurts every monster in its 45x17x45 box for 9 and heals the
players in that box by the drained total, split as `drained / (players * 2.5)`.
A zombie inside the box loses exactly 9, a zombie 30 blocks away keeps its
health, and a player's deliberate 10-point wound is healed back by 3.6; an altar
with a wrong ingredient starts nothing. The box and the heal split are pure
rules with tests.

Slice 10 proves the **time shift** family in game: the level-1 ritual (clock +
iron ingot in the altar, one clock as incense) moves the shared day clock by
1000 ticks per clock, read in the Overworld before and after while the ritual
runs in the End, and leaves the End's own clock to its normal ticking instead of
writing it. The jar adds the shift to every server level's day time, which is
one shared clock and so moved once per level (an upstream defect); the port
moves it exactly once. A wrong altar ingredient starts nothing and keeps the
clock. `time_shift` is a pure rule with a test.

Slice 11 proves the **brazier's empty-hand clicks** in game: a burning brazier
ignores a plain click and goes out on a sneak click (the incense stays in it);
an unlit brazier keeps its incense on a sneak click (the jar only shows its
name) and gives it back on a plain one, which the player then picks up. The
four branches are one pure rule (`brazier_empty_hand`) with a test, and the
port fixes its own unlit-sneak branch, which used to drop the incense.

Slice 12 adds the **Staff**, the **mana** and the **Imbuer**: a staff carries a
spell and its uses in its custom data and, held like a bow and released after
the charge, casts the spell when the player's mana covers
`cost / (efficiency + 1)`, spending that mana and one use. Every player has 40
of 40 mana, regenerating one point every five ticks, saved as the
`rootsclassic:mana` attachment. The Imbuer takes a wooden rod and a spell powder
and, after 41 ticks, drops a staff carrying the powder's spell and the uses its
efficiency buys.

Slice 13 adds the **apple** staff component: a cast clears the caster's
effects and turns each bad one into its good counterpart (slowness into speed,
mining fatigue into haste, poison or wither into regeneration, blindness or
nausea into night vision, hunger into saturation, weakness into strength),
keeping the jar's duration and raising the amplifier by the spell's potency.
An effect with no counterpart is cleared, as the jar's clear-all does. The
other caster's effects and every other entity are untouched.

Slice 14 adds the **nether wart** staff component: a cast hurts every living
entity in the spell box but the caster for `5 + 3 * potency` with the jar's
`rootsclassic:fire` damage type (carried, with its `is_fire` and
`bypasses_armor` tag entries) and ignites it for `4 + 3 * potency` seconds,
skipping players when the common config's `disablePVP` is on. A potency-1 cast
takes 8 health from a cow and leaves it burning (~140 ticks); a cow outside the
box is untouched.

Slice 15 adds the **dandelion** staff component: a cast launches every living
entity in the spell box but the caster along the caster's look vector, with the
vertical part replaced by `1.0` at potency 0 and `1.0 + 0.5 * potency` above it.
A player target's motion is sent to their client (the jar's `hurtMarked`); a
mob's is set directly. A potency-0 cast lifts a cow to `Motion[1] = 1.0`
(potency 1: `1.5`); a cow outside the box stays at rest.

Slice 16 adds the **chorus** staff component: a cast moves the caster itself to
`pos + look * (8.0 + 8.0 * potency)` (the jar's `setPos`), so a level aim moves
8 blocks at potency 0 and 16 at potency 1 with the y kept, and nothing else is
touched. The destination is one pure rule (`chorus_target`) with a test.

Slice 17 adds the **peony** staff component: a cast collects every flower, tall
flower and double plant in the 10x10x3 box around the caster and heals the
caster by `collected / 2 + 2 * potency` (the jar's integer division). Ten
flowers heal exactly 5 at potency 0; with no flowers a potency-1 cast heals
exactly 2. The box, the plant classes and the heal are pure rules
(`peony_box`, `peony_counts`, `peony_heal`) with a test. The jar collects the
box every tick the staff is held, on a list shared by every caster; this port
collects it once, at the cast (recorded in `notes.md`).

Slice 18 adds the **lilac** staff component: a cast ray-traces `4 + 2 * size`
blocks and tries to grow the aimed block and its four horizontal neighbours on
`random.nextInt(5 - potency) < 2` (guaranteed at potency 3) - a nether wart
below age 3 gains one age, a bonemealable block is bone-mealed. The reach, the
roll's bound and the roll are pure rules (`lilac_reach`, `lilac_bound`,
`lilac_grows`) with a test. The jar chains the five grows with `&&`, so the
first refusal stops the rest; this port tries all five (recorded as a fixed
upstream defect in `notes.md`).

Slice 19 adds the **sunflower** staff component: a cast hurts every living
entity in the spell box but the caster - an undead target takes `5 + 4 *
potency`, burns for that many seconds and gets weakness and slowness
(amplifier `2 + potency`, 15 ticks), any other target takes `3 + 2 * potency`.
The jar keeps one running damage total across the targets (the second cow takes
the first one's share too) and hurts the undead twice; this port gives each
target its own share (recorded as a fixed upstream defect in `notes.md`). The
per-target damage, the burn and the amplifier are pure rules
(`sunflower_damage`, `sunflower_fire_seconds`, `sunflower_amplifier`) with a
test.

Slice 20 adds the **azure bluet** staff component: a cast ray-traces `4 + 2 *
size` blocks and destroys the aimed block when the cast's tier (`2 + potency`:
iron, diamond, netherite) can drop it and its destroy speed is not -1 (bedrock),
then each of its six neighbours on its own 50% draw. The tier, the destroy
condition, the reach and the neighbour order are pure rules (`azure_tier`,
`azure_destroys`, `azure_reach`, `AZURE_NEIGHBOURS`) with a test.

Slice 21 adds the **white tulip** staff component: a cast hurts every living
entity in the spell box but the caster for `5 + 3 * potency` and adds slowness
for `200 + 100 * potency` ticks at amplifier `potency`, skipping a player
target when the common config's `disablePVP` is on. A potency-0 cast takes 5
health from a cow and slows it (amplifier 0); a cow outside the box is
untouched. The damage and the slowness are pure rules (`white_tulip_damage`,
`white_tulip_slowness_ticks`) with a test.

Slice 22 adds the **blue orchid** staff component: a cast aimed at a soil block
(the three vanilla stone/dirt/sand tags, grass or gravel) turns a grass block
into dirt and copies the state above it, launches every living target in the
block's `+/- size` box to `0.65 + nextDouble() + 0.25 * potency`, and writes the
decoration ring around the block on the jar's own draws. The soil family, the
lift, the reach and the ring are pure rules (`blue_orchid_soil`,
`blue_orchid_lift`, `blue_orchid_reach`, `BLUE_ORCHID_DECOR`) with a test.

Slice 23 adds the **pink tulip** staff component: a cast hurts every living
target in the spell box but the caster for `3 + 2 * potency` and heals the
caster `targets.size() * (1 + 0.5 * potency)`. The jar performs that heal
inside the target loop, so two targets heal twice (14 -> 18); this port applies
the same amount once (14 -> 16, recorded as a fixed upstream defect in
`notes.md`). Proven in game: two NoAI cows in the box 10 -> 7 each, the wounded
caster 14 -> 16, a cow outside the box untouched. The damage and the heal are
pure rules (`pink_tulip_damage`, `pink_tulip_heal`) with a test.

Slice 24 adds the **lily pad** staff component: a cast ray-traces `4 + 2 *
size` blocks and writes `water[level=15]` at the aimed block's above position
and at its west/east/north/south neighbours wherever the block there can be
replaced by water. Proven in game: aiming at a stone block with air above, the
five positions read `minecraft:water[level=15]` right after the cast while a
sixth position outside the cross stays air. The reach, the five offsets and the
water state are pure rules (`lily_pad_reach`, `LILY_PAD_OFFSETS`,
`LILY_PAD_WATER`, `lily_pad_replaces`) with a test.

Slice 25 adds the **radiant daisy** staff component: a cast walks a beam of
`200 + 100 * size` steps of `look * 0.25`, starting half a block ahead of the
caster at 1.5 above its feet, hurts the first living entity it meets in a 0.5
box for `12 + 3 * (potency + bounce)` and blinds it
`40 + 20 * (potency + bounce)`, skipping a player target when the common
config's `disablePVP` is on. An occluding block bounces the beam one axis at a
time at 0.5 potency per bounce. Proven in game: a potency-0 cast takes exactly
12 health from a 1000-health NoAI cow on the beam's line and leaves
`minecraft:blindness` on it, while a cow off the line keeps its health. The
steps, the start, the box, the damage, the blindness, the bounce and the axis
flip are pure rules (`radiant_steps`, `radiant_start`, `radiant_box`,
`radiant_damage`, `radiant_blindness`, `radiant_bounce`, `radiant_axis`) with a
test.

Slice 26 adds the **poisonous potato** staff component: a cast ray-traces
`4 + 2 * (int) size` blocks (10 at a size-0 staff) and a real - not
visual-only - lightning bolt strikes the named block, hurting what stands in
its 3-block box for 5 and setting it on fire. Proven in game: a NoAI cow beside
the aim reads 10 -> 5 health with `Fire` above zero while a cow 18 blocks away
keeps its health. The reach is a pure rule (`poisonous_potato_reach`) with a
test.

## The package

One flat `.hmod` — the SDK format the mod-API merge (#16941) introduced, which retired the
`.hnmod` container:

```text
rootsclassic.hmod
  horizon-mod.toml   the only manifest (id, name, version 0.2.26, api 0.2, side, capabilities, [native])
  Cargo.toml         one crate whose only dependency is the pinned SDK's horizon-mod-api
  src/lib.rs         the one #[mod_api::horizon_mod] impl Hooks: register, register_configs,
                     config_loading, loot_drops, consume_effect, player_tick_post, plus the
                     powder, bark-knife, staff and Imbuer Parts and their glue tests
  src/runtime.rs     the pure rules and their tests (each slice appended to the previous)
  assets/, data/     the carried content: textures, models, blockstates, lang, the herbs and items
                     (26.3 declarations), loot tables, recipes, the berry and bark tags, the
                     convention tags
  LICENSE, LICENSE-NOTICE.md, README.md, uses.json
```

There is no `content/` second package and no `mixins/` tree any more: the content half travels
inside the same file as the code, so one install gives the herbs, the items and the forage. The
retired 0.1.0 tree is kept as evidence under
`ports/_shared/evidence/rootsclassic/retired-hnmod-0.1.0/`.

Local-only until publishing is approved (ARCHITECTURE.md §8); licence MIT, rank 0, see
`LICENSE-NOTICE.md`.

## Run it

The pipeline is GitHub-hosted (`ports/tools/gh-slice.sh` on the
`test/github-actions-rootsclassic` branch of the author repo): the workflow runs
fmt, test, clippy, the package build twice, `check`, `fits`, the native build and
`tools/e2e.sh` (default and inverted SELFTEST legs), and uploads the package as
`hmod-package-<runid>`; `gh-slice.sh mirror` verifies and deploys it.
`cargo horizon-mod build` packs; it does not compile against the game (the
launcher's `native-build` does).
`tools/carry_content.py --check` re-derives the whole carried content from the
ATM10 jar and compares it with `assets/` and `data/` (245 files, 0 pending).

The config the forage table and the knife read is `config/rootsclassic-common.toml`
in the game folder (the jar's own file and key names, written with the jar's
defaults when missing). `1` means "always", `0` means "never" for a forage
chance; the e2e uses both as its differential.
