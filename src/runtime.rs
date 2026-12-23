// The pure rules for Roots Classic slice 1: the forage table the jar's global
// loot modifier rolls, the config it reads, and the numbers its food items
// carry. This file is both the standalone Cargo library and the injected
// `game::rootsclassic` module (a support module may not carry `//!` file
// attributes), so its header is plain comments.
//
// No world access, no game types: `support.rs` reads the block, the tool and
// the config file and calls these functions. Upstream is
// `lootmodifiers/DropModifier.BlockDropModifier` and `registry/RootsFoods`.

/// The old root a short grass block may hide.
pub const OLD_ROOT: &str = "rootsclassic:old_root";
/// The verdant sprig a fully grown crop may hide.
pub const VERDANT_SPRIG: &str = "rootsclassic:verdant_sprig";
/// The infernal bulb a ripe nether wart may hide.
pub const INFERNAL_BULB: &str = "rootsclassic:infernal_bulb";
/// The dragon's eye a chorus flower may hide.
pub const DRAGONS_EYE: &str = "rootsclassic:dragons_eye";

/// `#rootsclassic:berries`, in the jar's tag order: the leaves roll picks one.
pub const BERRIES: [&str; 5] = [
    "rootsclassic:nightshade",
    "rootsclassic:blackcurrant",
    "rootsclassic:redcurrant",
    "rootsclassic:whitecurrant",
    "rootsclassic:elderberry",
];

/// The config file NeoForge generates for the jar's common config.
pub const CONFIG_FILE: &str = "rootsclassic-common.toml";

/// The jar's own ceiling for a `defineInRange(..., 0, 32767)` chance.
const MAX_CHANCE: u32 = 32_767;

/// The five `1/N` chances the jar's `[items]` section carries, with its
/// defaults: 0 never rolls, 1 always does. The section's one non-integer key,
/// `barkKnifeBlockStripChance`, is kept here too: it is the same file and the
/// same load.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Chances {
    old_root: u32,
    verdant_sprig: u32,
    infernal_bulb: u32,
    dragons_eye: u32,
    berries: u32,
    bark_strip: f64,
    staff_uses_basic: i32,
    staff_uses_efficiency: i32,
    disable_pvp: bool,
}

impl Default for Chances {
    /// `config/RootsConfig.Common`: the defaults the jar writes on first run.
    fn default() -> Self {
        Self {
            old_root: 40,
            verdant_sprig: 30,
            infernal_bulb: 20,
            dragons_eye: 10,
            berries: 25,
            bark_strip: BARK_STRIP_DEFAULT,
            staff_uses_basic: 15,
            staff_uses_efficiency: 15,
            disable_pvp: false,
        }
    }
}

impl Chances {
    /// The `oldRootDropChance` a short grass break rolls against.
    #[must_use]
    pub fn old_root(self) -> u32 {
        self.old_root
    }

    /// The `verdantSprigDropChance` a grown crop rolls against.
    #[must_use]
    pub fn verdant_sprig(self) -> u32 {
        self.verdant_sprig
    }

    /// The `infernalStemDropChance` a ripe nether wart rolls against.
    #[must_use]
    pub fn infernal_bulb(self) -> u32 {
        self.infernal_bulb
    }

    /// The `dragonsEyeDropChance` a chorus flower rolls against.
    #[must_use]
    pub fn dragons_eye(self) -> u32 {
        self.dragons_eye
    }

    /// The `berriesDropChance` a leaf block rolls against.
    #[must_use]
    pub fn berries(self) -> u32 {
        self.berries
    }

    /// The `barkKnifeBlockStripChance` the bark knife rolls against.
    #[must_use]
    pub fn bark_strip(self) -> f64 {
        self.bark_strip
    }

    /// `staffUsesBasic`: the uses an unmodified staff has.
    #[must_use]
    pub fn staff_uses_basic(self) -> i32 {
        self.staff_uses_basic
    }

    /// `staffUsesEfficiency`: the extra uses each efficiency level buys.
    #[must_use]
    pub fn staff_uses_efficiency(self) -> i32 {
        self.staff_uses_efficiency
    }

    /// `disablePVP`: whether damaging spells skip player targets.
    #[must_use]
    pub fn disable_pvp(self) -> bool {
        self.disable_pvp
    }

    /// Reads `[items]` and `[magic]` of a `rootsclassic-common.toml`, keeping
    /// each key's default when it is missing, unreadable or outside the jar's
    /// range (`0..=32767` for a chance, `0.1..=1.0` for the strip chance,
    /// `1..=100` for a staff use count; `disablePVP` is the section's one
    /// boolean). `[client]` is ignored.
    #[must_use]
    pub fn from_toml(text: &str) -> Self {
        let mut chances = Self::default();
        let mut section = "";
        for line in text.lines() {
            // The file is key = value with `#` comments; no value quotes a `#`.
            let line = line.split('#').next().unwrap_or_default().trim();
            if line.is_empty() {
                continue;
            }
            if line.starts_with('[') {
                section = line;
                continue;
            }
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            let (key, value) = (key.trim(), value.trim());
            if section == "[magic]" {
                if key == "disablePVP" {
                    match value {
                        "true" => chances.disable_pvp = true,
                        "false" => chances.disable_pvp = false,
                        _ => {}
                    }
                    continue;
                }
                let Ok(value) = value.parse::<i32>() else {
                    continue;
                };
                if !(1..=100).contains(&value) {
                    continue;
                }
                match key {
                    "staffUsesBasic" => chances.staff_uses_basic = value,
                    "staffUsesEfficiency" => chances.staff_uses_efficiency = value,
                    _ => {}
                }
                continue;
            }
            if section != "[items]" {
                continue;
            }
            // The section's one decimal key, parsed before the integer ones.
            if key == "barkKnifeBlockStripChance" {
                if let Ok(chance) = value.parse::<f64>()
                    && (BARK_STRIP_MIN..=BARK_STRIP_MAX).contains(&chance)
                {
                    chances.bark_strip = chance;
                }
                continue;
            }
            let Ok(value) = value.parse::<i64>() else {
                continue;
            };
            let Ok(value) = u32::try_from(value) else {
                continue;
            };
            if value > MAX_CHANCE {
                continue;
            }
            match key {
                "oldRootDropChance" => chances.old_root = value,
                "verdantSprigDropChance" => chances.verdant_sprig = value,
                "infernalStemDropChance" => chances.infernal_bulb = value,
                "dragonsEyeDropChance" => chances.dragons_eye = value,
                "berriesDropChance" => chances.berries = value,
                _ => {}
            }
        }
        chances
    }
}

/// What one kind of block break can forage.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Forage {
    /// Short grass hides an old root.
    OldRoot,
    /// A crop at its last age hides a verdant sprig.
    VerdantSprig,
    /// A ripe nether wart hides an infernal bulb.
    InfernalBulb,
    /// A chorus flower hides a dragon's eye.
    DragonsEye,
    /// Leaves that dropped no leaf block hide a berry.
    Berry,
}

/// The forage a broken block offers, before its chance roll.
///
/// `age` is the block's own `age` property, when it has one; `dropped_itself`
/// says the roll already produced the broken leaf block (shears or silk
/// touch), which upstream refuses for the berry roll.
#[must_use]
pub fn classify(block: &str, age: Option<u8>, dropped_itself: bool) -> Option<Forage> {
    match block {
        "minecraft:short_grass" => Some(Forage::OldRoot),
        "minecraft:wheat" | "minecraft:carrots" | "minecraft:potatoes" => {
            (age == Some(7)).then_some(Forage::VerdantSprig)
        }
        "minecraft:beetroots" => (age == Some(3)).then_some(Forage::VerdantSprig),
        "minecraft:nether_wart" => (age == Some(3)).then_some(Forage::InfernalBulb),
        "minecraft:chorus_flower" => Some(Forage::DragonsEye),
        _ if is_leaves(block) && !dropped_itself => Some(Forage::Berry),
        _ => None,
    }
}

/// The `1/N` chance `forage` rolls against.
#[must_use]
pub fn chance(chances: Chances, forage: Forage) -> u32 {
    match forage {
        Forage::OldRoot => chances.old_root,
        Forage::VerdantSprig => chances.verdant_sprig,
        Forage::InfernalBulb => chances.infernal_bulb,
        Forage::DragonsEye => chances.dragons_eye,
        Forage::Berry => chances.berries,
    }
}

/// `random.nextInt(chance) == 0`: one draw in `chance` hits. A chance of 0
/// never rolls (the config's "off"), 1 always does.
#[must_use]
pub fn rolls(chance: u32, draw: u32) -> bool {
    chance != 0 && draw.is_multiple_of(chance)
}

/// The berry a leaf roll drops: upstream takes a random entry of
/// `#rootsclassic:berries`, so a draw cycles the five.
#[must_use]
pub fn berry(draw: usize) -> &'static str {
    BERRIES[draw % BERRIES.len()]
}

/// The health a `rootsclassic:heal` consume effect reaches: the player's
/// health plus `amount`, or their health unchanged for a nonsense amount. The
/// game caps the result at the player's maximum.
#[must_use]
pub fn heal_target(current: f32, amount: f32) -> f32 {
    if amount.is_finite() && amount > 0.0 {
        current + amount
    } else {
        current
    }
}

/// A broken block is leaves when its id ends in `_leaves`, as every vanilla
/// leaf block does (upstream asks `instanceof LeavesBlock`).
fn is_leaves(block: &str) -> bool {
    block.ends_with("_leaves")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_the_jar() {
        let chances = Chances::default();
        assert_eq!(chances.old_root(), 40);
        assert_eq!(chances.verdant_sprig(), 30);
        assert_eq!(chances.infernal_bulb(), 20);
        assert_eq!(chances.dragons_eye(), 10);
        assert_eq!(chances.berries(), 25);
    }

    #[test]
    fn parses_every_items_key() {
        let text = "\
# Settings related to actual gameplay-affecting features
[items]
	oldRootDropChance = 7
	verdantSprigDropChance = 6
	infernalStemDropChance = 5
	dragonsEyeDropChance = 4
	berriesDropChance = 3
	barkKnifeBlockStripChance = 0.3
[magic]
	staffUses = 65
";
        let chances = Chances::from_toml(text);
        assert_eq!(chances.old_root(), 7);
        assert_eq!(chances.verdant_sprig(), 6);
        assert_eq!(chances.infernal_bulb(), 5);
        assert_eq!(chances.dragons_eye(), 4);
        assert_eq!(chances.berries(), 3);
    }

    #[test]
    fn magic_section_does_not_leak_into_the_items_keys() {
        // `staffUses` and the other [magic] keys share the file; none of them
        // may be read as a chance.
        let text = "[magic]\nstaffUses = 65\nefficiencyBonusUses = 32\n";
        let chances = Chances::from_toml(text);
        assert_eq!(chances, Chances::default());
    }

    #[test]
    fn a_missing_or_broken_value_keeps_its_default() {
        for text in [
            "oldRootDropChance = 70000\n",  // out of the jar's 0..=32767
            "oldRootDropChance = -4\n",     // negative
            "oldRootDropChance = always\n", // not a number
            "oldRootDropChance =\n",
            "[items]\n", // no keys at all
            "",
        ] {
            assert_eq!(
                Chances::from_toml(text).old_root(),
                40,
                "text {text:?} must keep the default"
            );
        }
    }

    #[test]
    fn zero_and_one_are_the_jar_s_off_and_always() {
        assert!(!rolls(0, 0), "chance 0 never rolls");
        assert!(rolls(1, 0), "chance 1 always rolls");
        assert!(rolls(1, 999));
    }

    #[test]
    fn a_roll_is_the_draw_modulo_the_chance() {
        // `random.nextInt(chance) == 0`: exactly one draw in `chance` hits.
        assert!(rolls(40, 0));
        assert!(!rolls(40, 39));
        assert!(rolls(40, 40));
        assert!(!rolls(40, 41));
        assert!(rolls(20, 120));
    }

    #[test]
    fn short_grass_forages_an_old_root() {
        assert_eq!(
            classify("minecraft:short_grass", None, false),
            Some(Forage::OldRoot)
        );
        // `tall_grass` is a DoublePlantBlock upstream, not a TallGrassBlock.
        assert_eq!(classify("minecraft:tall_grass", None, false), None);
        assert_eq!(classify("minecraft:grass", None, false), None);
    }

    #[test]
    fn only_a_fully_grown_crop_forages_a_verdant_sprig() {
        for (block, ripe) in [
            ("minecraft:wheat", 7),
            ("minecraft:carrots", 7),
            ("minecraft:potatoes", 7),
            ("minecraft:beetroots", 3),
        ] {
            assert_eq!(
                classify(block, Some(ripe), false),
                Some(Forage::VerdantSprig),
                "{block} at its last age"
            );
            assert_eq!(
                classify(block, Some(ripe - 1), false),
                None,
                "{block} one age short"
            );
            assert_eq!(classify(block, None, false), None, "{block} with no age");
        }
        assert_eq!(classify("minecraft:melon_stem", Some(7), false), None);
    }

    #[test]
    fn nether_wart_needs_its_last_age_and_a_chorus_flower_needs_nothing() {
        assert_eq!(
            classify("minecraft:nether_wart", Some(3), false),
            Some(Forage::InfernalBulb)
        );
        assert_eq!(classify("minecraft:nether_wart", Some(2), false), None);
        assert_eq!(
            classify("minecraft:chorus_flower", None, false),
            Some(Forage::DragonsEye)
        );
    }

    #[test]
    fn leaves_forage_a_berry_only_when_they_did_not_drop_themselves() {
        assert_eq!(
            classify("minecraft:oak_leaves", None, false),
            Some(Forage::Berry)
        );
        assert_eq!(
            classify("minecraft:azalea_leaves", None, false),
            Some(Forage::Berry)
        );
        // Shears, or a silk-touch roll, already dropped the leaf block.
        assert_eq!(classify("minecraft:oak_leaves", None, true), None);
        assert_eq!(classify("minecraft:oak_log", None, false), None);
    }

    #[test]
    fn nothing_else_forages() {
        for block in [
            "minecraft:stone",
            "minecraft:dirt",
            "minecraft:grass_block",
            "minecraft:poppy",
            "minecraft:oak_log",
            "rootsclassic:flare_orchid",
        ] {
            assert_eq!(classify(block, None, false), None, "{block}");
        }
    }

    #[test]
    fn the_chance_of_a_forage_kind_comes_from_its_config_key() {
        let chances = Chances {
            old_root: 1,
            verdant_sprig: 2,
            infernal_bulb: 3,
            dragons_eye: 4,
            berries: 5,
            ..Chances::default()
        };
        assert_eq!(chance(chances, Forage::OldRoot), 1);
        assert_eq!(chance(chances, Forage::VerdantSprig), 2);
        assert_eq!(chance(chances, Forage::InfernalBulb), 3);
        assert_eq!(chance(chances, Forage::DragonsEye), 4);
        assert_eq!(chance(chances, Forage::Berry), 5);
    }

    #[test]
    fn the_berry_tag_holds_the_five_berries_in_the_jar_s_order() {
        assert_eq!(BERRIES.len(), 5);
        assert_eq!(berry(0), "rootsclassic:nightshade");
        assert_eq!(berry(4), "rootsclassic:elderberry");
        assert_eq!(berry(5), berry(0), "the draw wraps");
    }

    #[test]
    fn healing_adds_the_amount_and_ignores_a_nonsense_one() {
        assert_eq!(heal_target(10.0, 2.0), 12.0);
        assert_eq!(heal_target(10.0, 5.0), 15.0);
        assert_eq!(heal_target(10.0, 0.0), 10.0);
        assert_eq!(heal_target(10.0, -3.0), 10.0);
        assert_eq!(heal_target(10.0, f32::NAN), 10.0);
        assert_eq!(heal_target(10.0, f32::INFINITY), 10.0);
    }
}

// ---------------------------------------------------------------------------
// Slice 2 — the powder chain: growth powder and mutating powder.
//
// The rules below are upstream's `MutatingPowderItem`/`MutagenRecipe` (the
// three `mutations/*` subclasses) and `GrowthPowderItem`, with no world access:
// `lib.rs` reads the level and the player and hands the values in. They are
// appended to slice 1's file, so `runtime.rs` is no longer byte-identical to
// the retired 0.1.0 bundle's copy (the migration's proof, not a running rule).

/// `RootsUtil.getRayTrace(level, player, 4)`: the mutating powder's reach.
pub const POWDER_REACH: u32 = 4;

/// The powder's ray moves this far per sample; ten samples make a block.
pub const RAY_STEP: f64 = 0.1;

/// `MutatingPowderItem`'s item-entity box: `pos ± 2` blocks on every axis.
pub const MUTATION_BOX: f64 = 2.0;

/// The herb one mutation makes and the vanilla flower it grows from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mutation {
    /// Blue orchid, a blaze rod and a lava bucket, in the Nether, ringed by netherrack.
    FlareOrchid,
    /// A poppy and a coal block, in The End, above obsidian, under Slowness.
    MidnightBloom,
    /// An oxeye daisy, glowstone and prismarine crystals, at noon, under Night Vision.
    RadiantDaisy,
}

impl Mutation {
    /// `MutagenManager.reload`'s order, which is the order the recipes are tried.
    pub const ALL: [Self; 3] = [Self::MidnightBloom, Self::FlareOrchid, Self::RadiantDaisy];

    /// The vanilla block the flower must be (`MutagenRecipe.plantBlock`).
    #[must_use]
    pub fn base(self) -> &'static str {
        match self {
            Self::FlareOrchid => "minecraft:blue_orchid",
            Self::MidnightBloom => "minecraft:poppy",
            Self::RadiantDaisy => "minecraft:oxeye_daisy",
        }
    }

    /// The herb the block becomes (`MutagenRecipe.result`).
    #[must_use]
    pub fn result(self) -> &'static str {
        match self {
            Self::FlareOrchid => "rootsclassic:flare_orchid",
            Self::MidnightBloom => "rootsclassic:midnight_bloom",
            Self::RadiantDaisy => "rootsclassic:radiant_daisy",
        }
    }

    /// The item entities the box must hold and nothing else (`addIngredient`).
    #[must_use]
    pub fn ingredients(self) -> &'static [&'static str] {
        match self {
            Self::FlareOrchid => &["minecraft:blaze_rod", "minecraft:lava_bucket"],
            Self::MidnightBloom => &["minecraft:coal_block"],
            Self::RadiantDaisy => &["minecraft:glowstone", "minecraft:prismarine_crystals"],
        }
    }
}

/// Everything `MutagenRecipe.matches` reads, as values: the block the powder's
/// ray landed on, where it is, what the player carries and what lies around it.
#[derive(Debug, Clone, Copy)]
pub struct MutagenScene<'a> {
    /// The id of the block the ray landed on (`level.getBlockState(pos)`).
    pub base: &'a str,
    /// The dimension's id (`level.dimension()`).
    pub dimension: &'a str,
    /// `level.getDayTime()`.
    pub day_time: i64,
    /// The block two below `base`.
    pub below2: &'a str,
    /// The eight horizontal neighbours, in the order
    /// `east, west, north, south, east+north, west+south, north+west, south+east`.
    pub neighbours: [&'a str; 8],
    /// The item ids of the item entities in the box, one entry per entity.
    pub items: &'a [&'a str],
    /// The ids of the effects the player carries.
    pub effects: &'a [&'a str],
}

/// The mutation this scene satisfies, tried in `MutagenManager.reload`'s order.
///
/// The box's stacks must be **exactly** the recipe's inputs: upstream removes
/// each required stack once and refuses the recipe when anything is left, so a
/// bystander drop in the box stops the mutation.
#[must_use]
pub fn mutation(scene: &MutagenScene<'_>) -> Option<Mutation> {
    Mutation::ALL
        .into_iter()
        .find(|recipe| matches(scene, *recipe))
}

/// One recipe against one scene: the base flower, exactly its ingredients, and
/// that recipe's own extra conditions.
fn matches(scene: &MutagenScene<'_>, recipe: Mutation) -> bool {
    if scene.base != recipe.base() || !exact_items(recipe.ingredients(), scene.items) {
        return false;
    }
    let has = |effect: &str| scene.effects.contains(&effect);
    match recipe {
        Mutation::FlareOrchid => {
            scene.dimension == "minecraft:the_nether"
                && has("minecraft:fire_resistance")
                && scene
                    .neighbours
                    .iter()
                    .all(|neighbour| *neighbour == "minecraft:netherrack")
        }
        Mutation::MidnightBloom => {
            scene.dimension == "minecraft:the_end"
                && scene.below2 == "minecraft:obsidian"
                && has("minecraft:slowness")
        }
        Mutation::RadiantDaisy => {
            scene.dimension == "minecraft:overworld"
                && has("minecraft:night_vision")
                && scene.day_time > 5000
                && scene.day_time < 7000
        }
    }
}

/// `MutagenRecipe.matches`'s item test: every wanted stack removes one found
/// stack by item, and nothing may be left over. Counts do not matter, as
/// `ItemStack.isSameItem` ignores them.
fn exact_items(wanted: &[&str], found: &[&str]) -> bool {
    if wanted.len() != found.len() {
        return false;
    }
    let mut pool = found.to_vec();
    for item in wanted {
        let Some(index) = pool.iter().position(|candidate| candidate == item) else {
            return false;
        };
        pool.swap_remove(index);
    }
    pool.is_empty()
}

/// What `GrowthPowderItem.applyGrowthHere` does to a block, before it asks
/// whether the block can be bone-mealed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Growth {
    /// Dirt becomes a grass block.
    Grass,
    /// Water with air above grows a lily pad above it.
    LilyPad,
}

/// The growth powder's special cases: dirt, and water with air above.
///
/// Anything else is left to the bone-meal attempt, which refuses a block that
/// cannot grow and is the success signal the powder is consumed on.
#[must_use]
pub fn growth(block: &str, above: &str) -> Option<Growth> {
    match block {
        "minecraft:dirt" => Some(Growth::Grass),
        "minecraft:water" if above == "minecraft:air" => Some(Growth::LilyPad),
        _ => None,
    }
}

/// The block positions `RootsUtil.getRayTrace` tests: `reach * 10` samples of
/// `RAY_STEP` from the eye along `look`, as block positions (`BlockPos.containing`
/// floors each coordinate).
pub fn ray_steps(eye: [f64; 3], look: [f64; 3], reach: u32) -> impl Iterator<Item = [i32; 3]> {
    (1..=reach.saturating_mul(10)).map(move |step| {
        let travelled = RAY_STEP * f64::from(step);
        [
            (eye[0] + look[0] * travelled).floor() as i32,
            (eye[1] + look[1] * travelled).floor() as i32,
            (eye[2] + look[2] * travelled).floor() as i32,
        ]
    })
}

#[cfg(test)]
mod powder_tests {
    use super::*;

    const NETHERRACK: [&str; 8] = ["minecraft:netherrack"; 8];

    fn flare<'a>(items: &'a [&'a str], effects: &'a [&'a str]) -> MutagenScene<'a> {
        MutagenScene {
            base: "minecraft:blue_orchid",
            dimension: "minecraft:the_nether",
            day_time: 18_000,
            below2: "minecraft:dirt",
            neighbours: NETHERRACK,
            items,
            effects,
        }
    }

    fn bloom<'a>(below2: &'a str, dimension: &'a str, effects: &'a [&'a str]) -> MutagenScene<'a> {
        MutagenScene {
            base: "minecraft:poppy",
            dimension,
            below2,
            ..flare(&["minecraft:coal_block"], effects)
        }
    }

    fn daisy<'a>(day_time: i64, effects: &'a [&'a str]) -> MutagenScene<'a> {
        const ITEMS: [&str; 2] = ["minecraft:glowstone", "minecraft:prismarine_crystals"];
        MutagenScene {
            base: "minecraft:oxeye_daisy",
            dimension: "minecraft:overworld",
            day_time,
            ..flare(&ITEMS, effects)
        }
    }

    #[test]
    fn the_powder_ray_walks_ten_steps_a_block() {
        let eye = [0.5, 1.5, 0.5];
        let look = [1.0, 0.0, 0.0];
        let mut steps = ray_steps(eye, look, POWDER_REACH);
        assert_eq!(
            steps.next(),
            Some([0, 1, 0]),
            "the first sample is 0.1 away"
        );
        let fifth = ray_steps(eye, look, POWDER_REACH).nth(4);
        assert_eq!(fifth, Some([1, 1, 0]), "the fifth sample crosses into x+1");
        assert_eq!(ray_steps(eye, look, POWDER_REACH).last(), Some([4, 1, 0]));
        assert_eq!(ray_steps(eye, look, POWDER_REACH).count(), 40);
        assert_eq!(POWDER_REACH, 4);
    }

    #[test]
    fn the_flare_orchid_needs_the_nether_ring_and_fire_resistance() {
        let items = ["minecraft:blaze_rod", "minecraft:lava_bucket"];
        let effects = ["minecraft:fire_resistance"];
        assert_eq!(
            mutation(&flare(&items, &effects)),
            Some(Mutation::FlareOrchid)
        );
        let mut overworld = flare(&items, &effects);
        overworld.dimension = "minecraft:overworld";
        assert_eq!(mutation(&overworld), None, "not the Nether");
        let mut ring = flare(&items, &effects);
        ring.neighbours[5] = "minecraft:stone";
        assert_eq!(mutation(&ring), None, "one neighbour is not netherrack");
        assert_eq!(
            mutation(&flare(&items, &[])),
            None,
            "without fire resistance"
        );
    }

    #[test]
    fn the_midnight_bloom_needs_obsidian_two_below_and_slowness() {
        let effects = ["minecraft:slowness"];
        assert_eq!(
            mutation(&bloom("minecraft:obsidian", "minecraft:the_end", &effects)),
            Some(Mutation::MidnightBloom)
        );
        assert_eq!(
            mutation(&bloom("minecraft:stone", "minecraft:the_end", &effects)),
            None,
            "the second block below must be obsidian"
        );
        assert_eq!(
            mutation(&bloom(
                "minecraft:obsidian",
                "minecraft:overworld",
                &effects
            )),
            None,
            "not The End"
        );
        assert_eq!(
            mutation(&bloom("minecraft:obsidian", "minecraft:the_end", &[])),
            None,
            "without slowness"
        );
    }

    #[test]
    fn the_radiant_daisy_needs_noon_and_night_vision() {
        let effects = ["minecraft:night_vision"];
        assert_eq!(
            mutation(&daisy(6000, &effects)),
            Some(Mutation::RadiantDaisy)
        );
        // Upstream's `> 5000 && < 7000`, both ends exclusive.
        for day in [5000, 4999, 7000, 7001] {
            assert_eq!(mutation(&daisy(day, &effects)), None, "day time {day}");
        }
        assert!(mutation(&daisy(6001, &effects)).is_some());
        assert_eq!(mutation(&daisy(6000, &[])), None, "without night vision");
    }

    #[test]
    fn the_items_must_be_exactly_the_recipe() {
        let effects = ["minecraft:fire_resistance"];
        let exact = ["minecraft:blaze_rod", "minecraft:lava_bucket"];
        assert!(mutation(&flare(&exact, &effects)).is_some());
        let extra = [
            "minecraft:blaze_rod",
            "minecraft:lava_bucket",
            "minecraft:stick",
        ];
        assert_eq!(
            mutation(&flare(&extra, &effects)),
            None,
            "a bystander stack stops the mutation, as upstream's exact match does"
        );
        let duplicate = ["minecraft:blaze_rod", "minecraft:blaze_rod"];
        assert_eq!(mutation(&flare(&duplicate, &effects)), None);
        assert_eq!(
            mutation(&flare(&[], &effects)),
            None,
            "no items, no mutation"
        );
        assert_eq!(mutation(&flare(&["minecraft:lava_bucket"], &effects)), None);
    }

    #[test]
    fn the_wrong_flower_never_mutates() {
        let items = ["minecraft:blaze_rod", "minecraft:lava_bucket"];
        let effects = ["minecraft:fire_resistance"];
        let mut dandelion = flare(&items, &effects);
        dandelion.base = "minecraft:dandelion";
        assert_eq!(mutation(&dandelion), None);
        let mut poppy = flare(&items, &effects);
        poppy.base = "minecraft:poppy";
        assert_eq!(mutation(&poppy), None, "a poppy is not the flare base");
    }

    #[test]
    fn growth_powder_knows_dirt_and_water() {
        assert_eq!(
            growth("minecraft:dirt", "minecraft:air"),
            Some(Growth::Grass)
        );
        assert_eq!(
            growth("minecraft:water", "minecraft:air"),
            Some(Growth::LilyPad)
        );
        assert_eq!(
            growth("minecraft:water", "minecraft:stone"),
            None,
            "a covered water block grows nothing"
        );
        assert_eq!(growth("minecraft:stone", "minecraft:air"), None);
        assert_eq!(growth("minecraft:grass_block", "minecraft:air"), None);
    }
}

// ---------------------------------------------------------------------------
// Slice 3 - the bark knife and the six barks.
//
// Upstream is `DruidKnifeItem` (its two block maps and its `hurtAndBreak`) and
// the `barkKnifeBlockStripChance` key of `config/RootsConfig`. No world access:
// `lib.rs` reads the clicked block, the held stack and the level's random.

/// The bark item of each wood species the jar's knife peels, in its map order.
pub const BARKS: [&str; 6] = [
    "rootsclassic:oak_bark",
    "rootsclassic:spruce_bark",
    "rootsclassic:birch_bark",
    "rootsclassic:jungle_bark",
    "rootsclassic:acacia_bark",
    "rootsclassic:dark_oak_bark",
];

/// `barkKnifeBlockStripChance`'s default.
pub const BARK_STRIP_DEFAULT: f64 = 0.3;
/// The low end of the jar's `defineInRange(…, 0.1, 1.0)`.
pub const BARK_STRIP_MIN: f64 = 0.1;
/// The high end: 1 always strips.
pub const BARK_STRIP_MAX: f64 = 1.0;

/// One block the bark knife peels: the bark it drops and the block it may
/// become.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Peeling {
    /// The bark item (`DruidKnifeItem.BLOCK_BARK_MAP`).
    pub bark: &'static str,
    /// The stripped block (`BLOCK_STRIPPING_MAP`); the peeled block's `axis`
    /// is kept by the caller.
    pub stripped: &'static str,
}

/// The jar's two maps as one table: (block, bark, stripped), every species'
/// log and wood. Crimson and warped are commented out upstream and absent.
const PEELINGS: [(&str, &str, &str); 12] = [
    (
        "minecraft:oak_log",
        "rootsclassic:oak_bark",
        "minecraft:stripped_oak_log",
    ),
    (
        "minecraft:oak_wood",
        "rootsclassic:oak_bark",
        "minecraft:stripped_oak_wood",
    ),
    (
        "minecraft:spruce_log",
        "rootsclassic:spruce_bark",
        "minecraft:stripped_spruce_log",
    ),
    (
        "minecraft:spruce_wood",
        "rootsclassic:spruce_bark",
        "minecraft:stripped_spruce_wood",
    ),
    (
        "minecraft:birch_log",
        "rootsclassic:birch_bark",
        "minecraft:stripped_birch_log",
    ),
    (
        "minecraft:birch_wood",
        "rootsclassic:birch_bark",
        "minecraft:stripped_birch_wood",
    ),
    (
        "minecraft:jungle_log",
        "rootsclassic:jungle_bark",
        "minecraft:stripped_jungle_log",
    ),
    (
        "minecraft:jungle_wood",
        "rootsclassic:jungle_bark",
        "minecraft:stripped_jungle_wood",
    ),
    (
        "minecraft:acacia_log",
        "rootsclassic:acacia_bark",
        "minecraft:stripped_acacia_log",
    ),
    (
        "minecraft:acacia_wood",
        "rootsclassic:acacia_bark",
        "minecraft:stripped_acacia_wood",
    ),
    (
        "minecraft:dark_oak_log",
        "rootsclassic:dark_oak_bark",
        "minecraft:stripped_dark_oak_log",
    ),
    (
        "minecraft:dark_oak_wood",
        "rootsclassic:dark_oak_bark",
        "minecraft:stripped_dark_oak_wood",
    ),
];

/// The peeling of a log or wood block, or None for anything the jar's maps do
/// not list.
#[must_use]
pub fn peeling(block: &str) -> Option<Peeling> {
    PEELINGS
        .iter()
        .find(|(name, _, _)| *name == block)
        .map(|&(_, bark, stripped)| Peeling { bark, stripped })
}

/// One point of wear on a knife whose `max` durability is stored as `damage`:
/// the new damage while it survives, None when this use breaks it.
///
/// Vanilla's `ItemStack.hurtAndBreak`: the stack breaks when the stored damage
/// reaches the maximum, so the maximum is never stored.
#[must_use]
pub fn wear(damage: u32, max: u32) -> Option<u32> {
    let next = damage.saturating_add(1);
    (next < max).then_some(next)
}

/// `random.nextDouble() < chance`: the strip roll of `barkKnifeBlockStripChance`.
#[must_use]
pub fn strips(chance: f64, draw: f64) -> bool {
    draw < chance
}

#[cfg(test)]
mod bark_tests {
    use super::*;

    #[test]
    fn every_log_and_wood_peels_to_its_bark_and_stripped_block() {
        for (species, bark) in [
            ("oak", "rootsclassic:oak_bark"),
            ("spruce", "rootsclassic:spruce_bark"),
            ("birch", "rootsclassic:birch_bark"),
            ("jungle", "rootsclassic:jungle_bark"),
            ("acacia", "rootsclassic:acacia_bark"),
            ("dark_oak", "rootsclassic:dark_oak_bark"),
        ] {
            let log = peeling(&format!("minecraft:{species}_log")).expect(species);
            assert_eq!(log.bark, bark, "{species} log");
            assert_eq!(log.stripped, format!("minecraft:stripped_{species}_log"));
            let wood = peeling(&format!("minecraft:{species}_wood")).expect(species);
            assert_eq!(wood.bark, bark, "{species} wood");
            assert_eq!(wood.stripped, format!("minecraft:stripped_{species}_wood"));
        }
    }

    #[test]
    fn nothing_else_is_peeled() {
        for block in [
            "minecraft:stone",
            "minecraft:oak_planks",
            "minecraft:stripped_oak_log",
            // The jar's map comments crimson and warped out.
            "minecraft:crimson_stem",
            "minecraft:warped_hyphae",
            "rootsclassic:flare_orchid",
        ] {
            assert_eq!(peeling(block), None, "{block}");
        }
    }

    #[test]
    fn one_use_wears_one_point_until_the_last() {
        assert_eq!(wear(0, 64), Some(1));
        assert_eq!(wear(62, 64), Some(63));
        // The use at 63 damage is the breaking one: vanilla breaks when the
        // stored damage reaches the maximum, it never stores 64.
        assert_eq!(wear(63, 64), None);
        assert_eq!(
            wear(0, 0),
            None,
            "an item with no durability cannot survive a use"
        );
        assert_eq!(wear(u32::MAX, 64), None, "no overflow on a nonsense damage");
    }

    #[test]
    fn the_strip_roll_is_a_strict_comparison() {
        assert!(strips(0.3, 0.0));
        assert!(strips(0.3, 0.2999));
        // `random.nextDouble() < chance`, so the boundary itself does not strip.
        assert!(!strips(0.3, 0.3));
        assert!(!strips(0.3, 0.4));
        assert!(strips(1.0, 0.999));
        assert!(!strips(0.1, 0.1));
    }

    #[test]
    fn the_strip_chance_has_the_jars_default_and_bounds() {
        assert_eq!(Chances::default().bark_strip(), 0.3);
        let parsed = Chances::from_toml("[items]\nbarkKnifeBlockStripChance = 0.5\n");
        assert_eq!(parsed.bark_strip(), 0.5);
        let always = Chances::from_toml("[items]\nbarkKnifeBlockStripChance = 1.0\n");
        assert_eq!(always.bark_strip(), 1.0);
        let lowest = Chances::from_toml("[items]\nbarkKnifeBlockStripChance = 0.1\n");
        assert_eq!(lowest.bark_strip(), 0.1);
    }

    #[test]
    fn a_strip_chance_outside_the_range_keeps_the_default() {
        for text in [
            "barkKnifeBlockStripChance = 0.0\n",
            "barkKnifeBlockStripChance = 0.05\n",
            "barkKnifeBlockStripChance = 1.5\n",
            "barkKnifeBlockStripChance = -1\n",
            "barkKnifeBlockStripChance = often\n",
            "[magic]\nbarkKnifeBlockStripChance = 0.9\n",
        ] {
            assert_eq!(
                Chances::from_toml(text).bark_strip(),
                0.3,
                "text {text:?} must keep the default"
            );
        }
    }
}

// ---------------------------------------------------------------------------
// Slice 4 - the mortar, the pestle and the component recipes.
//
// Upstream is `block/mortar/MortarBlockEntity` (its eight one-item slots, its
// insert/drop/pestle clicks), `recipe/ComponentRecipe` (the exact-multiset
// match, the modifier capacity and count) and the 22
// `data/rootsclassic/recipe/component/*.json` files. No world access: `lib.rs`
// reads the block entity's slots and the held stack and writes the result.

/// The mortar's slots: `new ItemStackHandler(8)`.
pub const MORTAR_SLOTS: usize = 8;

/// The dust that raises a spell's potency (`SpellData.potency`).
pub const GLOWSTONE_DUST: &str = "minecraft:glowstone_dust";
/// The dust that raises a spell's efficiency.
pub const REDSTONE: &str = "minecraft:redstone";
/// The dust that raises a spell's size.
pub const GUNPOWDER: &str = "minecraft:gunpowder";

/// The items a component recipe never counts as ingredients: the four roots
/// (which set the modifier capacity) and the three dusts (which set the
/// modifiers) - `ComponentRecipe.isSupplementItem`.
pub const SUPPLEMENTS: [&str; 7] = [
    OLD_ROOT,
    VERDANT_SPRIG,
    INFERNAL_BULB,
    DRAGONS_EYE,
    GLOWSTONE_DUST,
    REDSTONE,
    GUNPOWDER,
];

/// Whether `id` is a supplement: a root or a tuning dust.
#[must_use]
pub fn is_supplement(id: &str) -> bool {
    SUPPLEMENTS.contains(&id)
}

/// One component recipe: the effect the spell powder carries and the four
/// ingredients it is made of.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Component {
    /// The `effect` the powder's data names (`rootsclassic:allium`).
    pub effect: &'static str,
    /// The four ingredient item ids (`Ingredient.CODEC_NONEMPTY`, up to four).
    pub ingredients: [&'static str; 4],
}

/// The jar's 22 component recipes, in its file order (`data/rootsclassic/recipe/component`).
pub const COMPONENTS: [Component; 22] = [
    Component {
        effect: "rootsclassic:allium",
        ingredients: [
            "minecraft:allium",
            "minecraft:soul_sand",
            "minecraft:brown_mushroom",
            "rootsclassic:elderberry",
        ],
    },
    Component {
        effect: "rootsclassic:apple",
        ingredients: [
            "minecraft:apple",
            "minecraft:glistering_melon_slice",
            "minecraft:golden_apple",
            "rootsclassic:blackcurrant",
        ],
    },
    Component {
        effect: "rootsclassic:azure_bluet",
        ingredients: [
            "minecraft:azure_bluet",
            "minecraft:iron_ingot",
            "minecraft:spruce_sapling",
            "rootsclassic:whitecurrant",
        ],
    },
    Component {
        effect: "rootsclassic:blue_orchid",
        ingredients: [
            "minecraft:blue_orchid",
            "minecraft:prismarine_shard",
            "minecraft:lapis_lazuli",
            "minecraft:vine",
        ],
    },
    Component {
        effect: "rootsclassic:chorus",
        ingredients: [
            "minecraft:chorus_fruit",
            "minecraft:ender_pearl",
            "minecraft:purple_dye",
            "minecraft:popped_chorus_fruit",
        ],
    },
    Component {
        effect: "rootsclassic:dandelion",
        ingredients: [
            "minecraft:dandelion",
            "minecraft:string",
            "minecraft:feather",
            "rootsclassic:whitecurrant",
        ],
    },
    Component {
        effect: "rootsclassic:flare_orchid",
        ingredients: [
            "minecraft:netherrack",
            "minecraft:magma_cream",
            "minecraft:blaze_rod",
            "rootsclassic:flare_orchid",
        ],
    },
    Component {
        effect: "rootsclassic:lilac",
        ingredients: [
            "minecraft:lilac",
            "minecraft:wheat",
            "minecraft:beetroot",
            "minecraft:vine",
        ],
    },
    Component {
        effect: "rootsclassic:lily_pad",
        ingredients: [
            "minecraft:lily_pad",
            "minecraft:wet_sponge",
            "minecraft:beetroot",
            "rootsclassic:blackcurrant",
        ],
    },
    Component {
        effect: "rootsclassic:midnight_bloom",
        ingredients: [
            "minecraft:obsidian",
            "minecraft:dragon_breath",
            "minecraft:diamond",
            "rootsclassic:midnight_bloom",
        ],
    },
    Component {
        effect: "rootsclassic:nether_wart",
        ingredients: [
            "minecraft:nether_wart",
            "minecraft:blaze_powder",
            "minecraft:coal",
            "minecraft:charcoal",
        ],
    },
    Component {
        effect: "rootsclassic:orange_tulip",
        ingredients: [
            "minecraft:orange_tulip",
            "minecraft:sponge",
            "minecraft:leather",
            "rootsclassic:redcurrant",
        ],
    },
    Component {
        effect: "rootsclassic:oxeye_daisy",
        ingredients: [
            "minecraft:oxeye_daisy",
            "minecraft:end_stone",
            "minecraft:gold_ingot",
            "minecraft:sugar",
        ],
    },
    Component {
        effect: "rootsclassic:peony",
        ingredients: [
            "minecraft:peony",
            "minecraft:melon",
            "minecraft:red_dye",
            "rootsclassic:nightshade",
        ],
    },
    Component {
        effect: "rootsclassic:pink_tulip",
        ingredients: [
            "minecraft:pink_tulip",
            "minecraft:melon_seeds",
            "minecraft:porkchop",
            "minecraft:granite",
        ],
    },
    Component {
        effect: "rootsclassic:poisonous_potato",
        ingredients: [
            "minecraft:poisonous_potato",
            "minecraft:glass",
            "minecraft:glowstone",
            "minecraft:sugar_cane",
        ],
    },
    Component {
        effect: "rootsclassic:poppy",
        ingredients: [
            "minecraft:poppy",
            "minecraft:red_mushroom",
            "minecraft:beef",
            "rootsclassic:redcurrant",
        ],
    },
    Component {
        effect: "rootsclassic:radiant_daisy",
        ingredients: [
            "minecraft:redstone_block",
            "minecraft:glowstone",
            "rootsclassic:nightshade",
            "rootsclassic:radiant_daisy",
        ],
    },
    Component {
        effect: "rootsclassic:red_tulip",
        ingredients: [
            "minecraft:red_tulip",
            "minecraft:nether_brick",
            "minecraft:quartz",
            "minecraft:red_sand",
        ],
    },
    Component {
        effect: "rootsclassic:rose_bush",
        ingredients: [
            "minecraft:rose_bush",
            "minecraft:fermented_spider_eye",
            "minecraft:iron_nugget",
            "minecraft:bone",
        ],
    },
    Component {
        effect: "rootsclassic:sunflower",
        ingredients: [
            "minecraft:sunflower",
            "minecraft:jack_o_lantern",
            "minecraft:bone_meal",
            "rootsclassic:elderberry",
        ],
    },
    Component {
        effect: "rootsclassic:white_tulip",
        ingredients: [
            "minecraft:white_tulip",
            "minecraft:snowball",
            "minecraft:birch_sapling",
            "rootsclassic:whitecurrant",
        ],
    },
];

/// The component recipe the mortar's items make, or None.
///
/// `ComponentRecipe.matches`: empty slots and supplements are skipped, and the
/// rest must be exactly one recipe's ingredients - each removed once, nothing
/// left over.
#[must_use]
pub fn matching(items: &[&str]) -> Option<&'static Component> {
    let found: Vec<&str> = items
        .iter()
        .copied()
        .filter(|id| !id.is_empty() && !is_supplement(id))
        .collect();
    COMPONENTS.iter().find(|component| {
        let mut pool = found.clone();
        let all = component.ingredients.iter().all(|wanted| {
            let Some(at) = pool.iter().position(|got| got == wanted) else {
                return false;
            };
            pool.remove(at);
            true
        });
        all && pool.is_empty()
    })
}

/// `ComponentRecipe.getModifierCapacity`: the strongest root's capacity, -1
/// with no root. A recipe that needs a mixin (`needsMixin`, the default) is
/// refused by the pestle when this is negative.
#[must_use]
pub fn modifier_capacity(items: &[&str]) -> i32 {
    let mut capacity = -1;
    for id in items {
        let value = match *id {
            OLD_ROOT => 0,
            VERDANT_SPRIG => 1,
            INFERNAL_BULB => 2,
            DRAGONS_EYE => 3,
            _ => continue,
        };
        capacity = capacity.max(value);
    }
    capacity
}

/// `ComponentRecipe.getModifierCount`: how many tuning dusts the mortar holds.
#[must_use]
pub fn modifier_count(items: &[&str]) -> usize {
    items
        .iter()
        .filter(|id| [GLOWSTONE_DUST, REDSTONE, GUNPOWDER].contains(id))
        .count()
}

/// What the tuning dusts add to the spell powder's data (`SpellData`): one
/// count per dust, each named after what it raises.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SpellModifiers {
    /// Glowstone: the spell's potency.
    pub potency: i32,
    /// Redstone: its efficiency.
    pub efficiency: i32,
    /// Gunpowder: its size.
    pub size: i32,
}

/// `SpellPowderItem.createData`: one count per dust over the whole mortar.
#[must_use]
pub fn spell_modifiers(items: &[&str]) -> SpellModifiers {
    let count = |wanted: &str| {
        i32::try_from(items.iter().filter(|id| **id == wanted).count()).unwrap_or(i32::MAX)
    };
    SpellModifiers {
        potency: count(GLOWSTONE_DUST),
        efficiency: count(REDSTONE),
        size: count(GUNPOWDER),
    }
}

/// Whether the mortar takes `held`: a free slot is needed, and a tuning dust
/// also needs room under the roots' capacity (`MortarBlockEntity.tryInsertItem`).
#[must_use]
pub fn can_insert(held: &str, items: &[&str]) -> bool {
    if items.iter().filter(|id| !id.is_empty()).count() >= MORTAR_SLOTS {
        return false;
    }
    if ![GLOWSTONE_DUST, REDSTONE, GUNPOWDER].contains(&held) {
        return true;
    }
    let count = i32::try_from(modifier_count(items)).unwrap_or(i32::MAX);
    count < modifier_capacity(items)
}

/// The first empty slot: `ItemStackHandler`'s insert target.
#[must_use]
pub fn empty_slot(items: &[&str]) -> Option<usize> {
    items.iter().position(|id| id.is_empty())
}

/// The highest filled slot: `InventoryUtil.getLastStack` scans down, and the
/// empty-hand click drops that one.
#[must_use]
pub fn last_slot(items: &[&str]) -> Option<usize> {
    items.iter().rposition(|id| !id.is_empty())
}

#[cfg(test)]
mod mortar_tests {
    use super::*;

    #[test]
    fn the_mortar_table_is_the_jars_twenty_two_component_recipes() {
        assert_eq!(COMPONENTS.len(), 22);
        let allium = matching(&[
            "minecraft:allium",
            "minecraft:soul_sand",
            "minecraft:brown_mushroom",
            "rootsclassic:elderberry",
        ])
        .expect("the allium recipe");
        assert_eq!(allium.effect, "rootsclassic:allium");
        // Every recipe matches its own ingredients, in any slot order.
        for component in &COMPONENTS {
            let mut items = component.ingredients;
            items.reverse();
            assert_eq!(
                matching(&items).map(|matched| matched.effect),
                Some(component.effect),
                "{}",
                component.effect
            );
        }
    }

    #[test]
    fn a_recipe_needs_exactly_its_four_ingredients() {
        let base = [
            "minecraft:allium",
            "minecraft:soul_sand",
            "minecraft:brown_mushroom",
        ];
        assert_eq!(matching(&base), None, "one ingredient short");
        let mut extra = base.to_vec();
        extra.push("rootsclassic:elderberry");
        extra.push("minecraft:stick");
        assert_eq!(matching(&extra), None, "a bystander stack stops it");
        let wrong = [
            "minecraft:allium",
            "minecraft:soul_sand",
            "minecraft:brown_mushroom",
            "minecraft:stick",
        ];
        assert_eq!(matching(&wrong), None, "a wrong fourth ingredient");
        let duplicate = [
            "minecraft:allium",
            "minecraft:allium",
            "minecraft:brown_mushroom",
            "rootsclassic:elderberry",
        ];
        assert_eq!(
            matching(&duplicate),
            None,
            "two of one kind are not two kinds"
        );
    }

    #[test]
    fn the_modifier_items_are_never_ingredients() {
        for supplement in SUPPLEMENTS {
            assert!(is_supplement(supplement), "{supplement}");
        }
        assert!(!is_supplement("minecraft:allium"));
        let with_modifiers = [
            "minecraft:allium",
            "minecraft:soul_sand",
            "minecraft:brown_mushroom",
            "rootsclassic:elderberry",
            OLD_ROOT,
            "minecraft:redstone",
        ];
        assert_eq!(
            matching(&with_modifiers).map(|matched| matched.effect),
            Some("rootsclassic:allium"),
            "the four roots and the three dusts are supplements"
        );
        let with_empty = [
            "minecraft:allium",
            "",
            "minecraft:soul_sand",
            "minecraft:brown_mushroom",
            "rootsclassic:elderberry",
        ];
        assert_eq!(
            matching(&with_empty).map(|matched| matched.effect),
            Some("rootsclassic:allium"),
            "an empty slot is skipped"
        );
    }

    #[test]
    fn the_modifier_capacity_is_the_strongest_root() {
        assert_eq!(modifier_capacity(&[]), -1, "no root: the pestle refuses");
        assert_eq!(modifier_capacity(&["minecraft:allium"]), -1);
        assert_eq!(modifier_capacity(&[OLD_ROOT]), 0);
        assert_eq!(modifier_capacity(&[VERDANT_SPRIG]), 1);
        assert_eq!(modifier_capacity(&[INFERNAL_BULB]), 2);
        assert_eq!(modifier_capacity(&[DRAGONS_EYE]), 3);
        assert_eq!(
            modifier_capacity(&[OLD_ROOT, DRAGONS_EYE, VERDANT_SPRIG]),
            3,
            "the strongest root wins"
        );
    }

    #[test]
    fn glowstone_redstone_and_gunpowder_fill_the_capacity_and_set_the_modifiers() {
        assert_eq!(modifier_count(&["minecraft:redstone"]), 1);
        assert_eq!(
            modifier_count(&[
                "minecraft:glowstone_dust",
                "minecraft:redstone",
                "minecraft:gunpowder"
            ]),
            3
        );
        assert_eq!(
            modifier_count(&["minecraft:redstone_block", OLD_ROOT]),
            0,
            "only the three dusts count"
        );
        let none = spell_modifiers(&["minecraft:allium"]);
        assert_eq!((none.potency, none.efficiency, none.size), (0, 0, 0));
        let some = spell_modifiers(&[
            "minecraft:glowstone_dust",
            "minecraft:glowstone_dust",
            "minecraft:redstone",
            "minecraft:gunpowder",
            "minecraft:allium",
        ]);
        assert_eq!(
            (some.potency, some.efficiency, some.size),
            (2, 1, 1),
            "potency is glowstone, efficiency redstone, size gunpowder"
        );
    }

    #[test]
    fn a_modifier_is_inserted_only_while_the_capacity_has_room() {
        assert!(
            !can_insert("minecraft:redstone", &[]),
            "no root, capacity -1: refused"
        );
        assert!(
            !can_insert("minecraft:redstone", &[OLD_ROOT]),
            "an old root alone is capacity 0: still refused"
        );
        assert!(can_insert("minecraft:redstone", &[VERDANT_SPRIG]));
        assert!(!can_insert(
            "minecraft:redstone",
            &[VERDANT_SPRIG, "minecraft:redstone"]
        ));
        assert!(can_insert(
            "minecraft:redstone",
            &[INFERNAL_BULB, "minecraft:redstone"]
        ));
        assert!(
            can_insert("minecraft:allium", &[]),
            "a plain ingredient only needs a free slot"
        );
        assert!(!can_insert(
            "minecraft:allium",
            &["minecraft:stone"; MORTAR_SLOTS]
        ));
    }

    #[test]
    fn the_first_free_slot_is_the_insert_target_and_the_last_filled_one_is_dropped() {
        let empty: [&str; MORTAR_SLOTS] = [""; MORTAR_SLOTS];
        assert_eq!(empty_slot(&empty), Some(0));
        let mut items = empty;
        items[0] = "minecraft:allium";
        items[1] = "minecraft:soul_sand";
        assert_eq!(empty_slot(&items), Some(2));
        assert_eq!(last_slot(&items), Some(1));
        items[6] = "minecraft:poppy";
        assert_eq!(
            last_slot(&items),
            Some(6),
            "the highest index, as InventoryUtil.getLastStack scans down"
        );
        assert_eq!(last_slot(&empty), None);
        assert_eq!(empty_slot(&["minecraft:stone"; MORTAR_SLOTS]), None);
    }
}

// ---------------------------------------------------------------------------
// Slice 5 - the altar, the ritual patterns and the ritual table.
//
// Upstream is `block/altar/AltarBlockEntity`, `ritual/RitualPillars`,
// `ritual/RitualRegistry`, `ritual/RitualEffect` and its `rituals/*`, and
// `recipe/RitualRecipe`. The game-facing half (the block entity, the clicks,
// the effects' world writes) is glue in `lib.rs`; the rules that decide
// *whether* a ritual starts and *which* one lives here.

/// A standing stone of a ritual's pattern.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PillarStone {
    /// `rootsclassic:mundane_standing_stone`, the inner ring.
    Mundane,
    /// `rootsclassic:attuned_standing_stone`, the outer ring one block up.
    Attuned,
}

/// One stone of a ritual's pattern, relative to the altar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pillar {
    /// The offset from the altar.
    pub offset: [i32; 3],
    /// Which stone stands there.
    pub stone: PillarStone,
}

/// The rings in one table, in `RitualPillars.getRitualPillars` order: level 1
/// checks the first eight (mundane, radius 3, on the altar's y), level 2 all
/// twelve (adding four attuned at radius 5, one block up).
const PILLARS: [Pillar; 12] = [
    Pillar {
        offset: [-3, 0, -3],
        stone: PillarStone::Mundane,
    },
    Pillar {
        offset: [-3, 0, 3],
        stone: PillarStone::Mundane,
    },
    Pillar {
        offset: [3, 0, -3],
        stone: PillarStone::Mundane,
    },
    Pillar {
        offset: [3, 0, 3],
        stone: PillarStone::Mundane,
    },
    Pillar {
        offset: [3, 0, 0],
        stone: PillarStone::Mundane,
    },
    Pillar {
        offset: [-3, 0, 0],
        stone: PillarStone::Mundane,
    },
    Pillar {
        offset: [0, 0, 3],
        stone: PillarStone::Mundane,
    },
    Pillar {
        offset: [0, 0, -3],
        stone: PillarStone::Mundane,
    },
    Pillar {
        offset: [5, 1, 0],
        stone: PillarStone::Attuned,
    },
    Pillar {
        offset: [-5, 1, 0],
        stone: PillarStone::Attuned,
    },
    Pillar {
        offset: [0, 1, 5],
        stone: PillarStone::Attuned,
    },
    Pillar {
        offset: [0, 1, -5],
        stone: PillarStone::Attuned,
    },
];

/// The pattern a ritual of `level` needs (0 none, 1 the mundane ring,
/// 2 both rings).
#[must_use]
pub fn pillars(level: u8) -> &'static [Pillar] {
    match level {
        0 => &PILLARS[..0],
        1 => &PILLARS[..8],
        _ => &PILLARS[..12],
    }
}

/// One ritual recipe slot: a plain item id, or a tag the game resolves
/// (`Ingredient` in the jar's JSON).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Slot {
    /// A named item.
    Item(&'static str),
    /// A tag's members (`minecraft:wool` is the only one the carried recipes use).
    Tag(&'static str),
}

/// The effect a ritual runs, as the jar's `RitualRegistry` names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Effect {
    /// `RitualCrafting`: drop the result item.
    Crafting,
    /// `RitualCauseRain`: make it rain.
    CauseRain,
    /// `RitualBanishRain`: stop the rain.
    BanishRain,
    /// `RitualLifeDrain`: hurt nearby monsters, heal nearby players.
    LifeDrain,
    /// `RitualGrow`: bone meal over a wide box.
    Grow,
    /// `RitualSacrifice`: hurt nearby living things, drop a seed.
    Sacrifice,
    /// `RitualSummoning`: summon the configured mob.
    Summoning,
    /// `RitualTimeShift`: advance the day clock by each clock incense.
    TimeShift,
}

/// What a ritual's `effectConfig` carries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// Nothing: the effect reads the world.
    None,
    /// `{"result": {"id": …}}`: the item a crafting ritual drops.
    Item(&'static str),
    /// `{"entity": …}`: the mob a summoning ritual spawns.
    Entity(&'static str),
}

/// One ritual recipe, as `data/rootsclassic/recipe/ritual/<id>.json` states it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ritual {
    /// The file path under `recipe/ritual` (`grow`, `crafting/runic_focus`).
    pub id: &'static str,
    /// The effect.
    pub effect: Effect,
    /// The standing-stone pattern (0, 1 or 2).
    pub level: u8,
    /// The altar's ingredients, one per altar slot.
    pub ingredients: &'static [Slot],
    /// The incenses the burning braziers around the altar must hold.
    pub incenses: &'static [Slot],
    /// The `effectConfig` the effect reads.
    pub outcome: Outcome,
}

/// The ticks a ritual runs (`AltarBlockEntity.RECIPE_PROGRESS_TIME`).
pub const RITUAL_TICKS: i32 = 200;

/// The jar's carried ritual recipes, in its file order. Eighteen crafting
/// recipes and the imbuer are not carried: their result or an ingredient item
/// is not in this port yet (`runic_focus`, `crystal_staff`, the living tools,
/// the armour sets, `charged_runic_focus`, `engraved_blade`). Flare is not
/// carried either: its whole effect is igniting entities, which the pin has no
/// helper for (its flint-and-steel loop reads the altar's own inventory, which
/// can never hold one). Mass breeding is blocked on setting an animal in love.
pub const RITUALS: [Ritual; 26] = [
    Ritual {
        id: "banish_rain",
        effect: Effect::BanishRain,
        level: 1,
        ingredients: &[Slot::Item("minecraft:wheat")],
        incenses: &[
            Slot::Item("minecraft:vine"),
            Slot::Item("rootsclassic:old_root"),
        ],
        outcome: Outcome::None,
    },
    Ritual {
        id: "cause_rain",
        effect: Effect::CauseRain,
        level: 1,
        ingredients: &[Slot::Item("minecraft:lily_pad")],
        incenses: &[Slot::Item("minecraft:vine")],
        outcome: Outcome::None,
    },
    Ritual {
        id: "crafting/accelerator_standing_stone",
        effect: Effect::Crafting,
        level: 2,
        ingredients: &[
            Slot::Item("rootsclassic:attuned_standing_stone"),
            Slot::Item("minecraft:glowstone_dust"),
            Slot::Item("minecraft:stone_bricks"),
        ],
        incenses: &[
            Slot::Item("rootsclassic:verdant_sprig"),
            Slot::Item("rootsclassic:infernal_bulb"),
            Slot::Item("minecraft:wheat"),
            Slot::Item("rootsclassic:jungle_bark"),
        ],
        outcome: Outcome::Item("rootsclassic:accelerator_standing_stone"),
    },
    Ritual {
        id: "crafting/aesthetic_standing_stone",
        effect: Effect::Crafting,
        level: 2,
        ingredients: &[
            Slot::Item("rootsclassic:attuned_standing_stone"),
            Slot::Item("minecraft:glowstone_dust"),
            Slot::Item("minecraft:mossy_stone_bricks"),
        ],
        incenses: &[],
        outcome: Outcome::Item("rootsclassic:aesthetic_standing_stone"),
    },
    Ritual {
        id: "crafting/entangler_standing_stone",
        effect: Effect::Crafting,
        level: 2,
        ingredients: &[
            Slot::Item("rootsclassic:attuned_standing_stone"),
            Slot::Item("minecraft:glowstone_dust"),
            Slot::Item("minecraft:cracked_stone_bricks"),
        ],
        incenses: &[
            Slot::Item("rootsclassic:verdant_sprig"),
            Slot::Item("rootsclassic:infernal_bulb"),
            Slot::Item("minecraft:wheat"),
            Slot::Item("rootsclassic:oak_bark"),
        ],
        outcome: Outcome::Item("rootsclassic:entangler_standing_stone"),
    },
    Ritual {
        id: "crafting/grower_standing_stone",
        effect: Effect::Crafting,
        level: 2,
        ingredients: &[
            Slot::Item("rootsclassic:attuned_standing_stone"),
            Slot::Item("minecraft:glowstone_dust"),
            Slot::Item("minecraft:stone"),
        ],
        incenses: &[
            Slot::Item("rootsclassic:verdant_sprig"),
            Slot::Item("rootsclassic:infernal_bulb"),
            Slot::Item("minecraft:wheat"),
            Slot::Item("rootsclassic:birch_bark"),
        ],
        outcome: Outcome::Item("rootsclassic:grower_standing_stone"),
    },
    Ritual {
        id: "crafting/healer_standing_stone",
        effect: Effect::Crafting,
        level: 2,
        ingredients: &[
            Slot::Item("rootsclassic:attuned_standing_stone"),
            Slot::Item("minecraft:redstone"),
            Slot::Item("minecraft:chiseled_stone_bricks"),
        ],
        incenses: &[
            Slot::Item("rootsclassic:verdant_sprig"),
            Slot::Item("rootsclassic:infernal_bulb"),
            Slot::Item("minecraft:wheat"),
            Slot::Item("minecraft:ghast_tear"),
        ],
        outcome: Outcome::Item("rootsclassic:healer_standing_stone"),
    },
    Ritual {
        id: "crafting/igniter_standing_stone",
        effect: Effect::Crafting,
        level: 2,
        ingredients: &[
            Slot::Item("rootsclassic:attuned_standing_stone"),
            Slot::Item("minecraft:redstone"),
            Slot::Item("minecraft:cracked_stone_bricks"),
        ],
        incenses: &[
            Slot::Item("rootsclassic:verdant_sprig"),
            Slot::Item("rootsclassic:infernal_bulb"),
            Slot::Item("minecraft:wheat"),
            Slot::Item("rootsclassic:acacia_bark"),
        ],
        outcome: Outcome::Item("rootsclassic:igniter_standing_stone"),
    },
    Ritual {
        id: "crafting/repulsor_standing_stone",
        effect: Effect::Crafting,
        level: 2,
        ingredients: &[
            Slot::Item("rootsclassic:attuned_standing_stone"),
            Slot::Item("minecraft:glowstone_dust"),
            Slot::Item("minecraft:chiseled_stone_bricks"),
        ],
        incenses: &[
            Slot::Item("rootsclassic:verdant_sprig"),
            Slot::Item("rootsclassic:infernal_bulb"),
            Slot::Item("minecraft:wheat"),
            Slot::Item("rootsclassic:spruce_bark"),
        ],
        outcome: Outcome::Item("rootsclassic:repulsor_standing_stone"),
    },
    Ritual {
        id: "crafting/vacuum_standing_stone",
        effect: Effect::Crafting,
        level: 2,
        ingredients: &[
            Slot::Item("rootsclassic:attuned_standing_stone"),
            Slot::Item("minecraft:glowstone_dust"),
            Slot::Item("minecraft:nether_bricks"),
        ],
        incenses: &[
            Slot::Item("rootsclassic:verdant_sprig"),
            Slot::Item("rootsclassic:infernal_bulb"),
            Slot::Item("minecraft:wheat"),
            Slot::Item("rootsclassic:dark_oak_bark"),
        ],
        outcome: Outcome::Item("rootsclassic:vacuum_standing_stone"),
    },
    Ritual {
        id: "grow",
        effect: Effect::Grow,
        level: 0,
        ingredients: &[
            Slot::Item("minecraft:redstone"),
            Slot::Item("minecraft:bone_meal"),
            Slot::Item("rootsclassic:verdant_sprig"),
        ],
        incenses: &[
            Slot::Item("minecraft:wheat"),
            Slot::Item("minecraft:beetroot"),
            Slot::Item("minecraft:potato"),
            Slot::Item("minecraft:carrot"),
        ],
        outcome: Outcome::None,
    },
    Ritual {
        id: "life_drain",
        effect: Effect::LifeDrain,
        level: 0,
        ingredients: &[
            Slot::Item("minecraft:blaze_powder"),
            Slot::Item("minecraft:bone"),
        ],
        incenses: &[
            Slot::Item("minecraft:wooden_sword"),
            Slot::Item("minecraft:wooden_axe"),
            Slot::Item("rootsclassic:dark_oak_bark"),
            Slot::Item("rootsclassic:birch_bark"),
        ],
        outcome: Outcome::None,
    },
    Ritual {
        id: "sacrifice",
        effect: Effect::Sacrifice,
        level: 2,
        ingredients: &[
            Slot::Item("minecraft:flint"),
            Slot::Item("minecraft:iron_sword"),
            Slot::Item("minecraft:bone"),
        ],
        incenses: &[
            Slot::Item("minecraft:blaze_powder"),
            Slot::Item("rootsclassic:dark_oak_bark"),
        ],
        outcome: Outcome::None,
    },
    Ritual {
        id: "summoning/cave_spider",
        effect: Effect::Summoning,
        level: 2,
        ingredients: &[
            Slot::Item("minecraft:string"),
            Slot::Item("minecraft:fermented_spider_eye"),
            Slot::Item("minecraft:bone"),
        ],
        incenses: &[
            Slot::Item("minecraft:coal"),
            Slot::Item("minecraft:nether_wart"),
        ],
        outcome: Outcome::Entity("minecraft:cave_spider"),
    },
    Ritual {
        id: "summoning/chicken",
        effect: Effect::Summoning,
        level: 1,
        ingredients: &[
            Slot::Item("minecraft:chicken"),
            Slot::Item("minecraft:feather"),
            Slot::Item("minecraft:bone"),
        ],
        incenses: &[
            Slot::Item("minecraft:wheat_seeds"),
            Slot::Item("minecraft:nether_wart"),
        ],
        outcome: Outcome::Entity("minecraft:chicken"),
    },
    Ritual {
        id: "summoning/cow",
        effect: Effect::Summoning,
        level: 1,
        ingredients: &[
            Slot::Item("minecraft:beef"),
            Slot::Item("minecraft:leather"),
            Slot::Item("minecraft:bone"),
        ],
        incenses: &[
            Slot::Item("minecraft:wheat_seeds"),
            Slot::Item("minecraft:nether_wart"),
        ],
        outcome: Outcome::Entity("minecraft:cow"),
    },
    Ritual {
        id: "summoning/creeper",
        effect: Effect::Summoning,
        level: 2,
        ingredients: &[
            Slot::Item("minecraft:gunpowder"),
            Slot::Item("minecraft:gunpowder"),
            Slot::Item("minecraft:bone"),
        ],
        incenses: &[
            Slot::Item("minecraft:coal"),
            Slot::Item("minecraft:nether_wart"),
        ],
        outcome: Outcome::Entity("minecraft:creeper"),
    },
    Ritual {
        id: "summoning/enderman",
        effect: Effect::Summoning,
        level: 2,
        ingredients: &[
            Slot::Item("minecraft:ender_pearl"),
            Slot::Item("minecraft:ender_pearl"),
            Slot::Item("minecraft:bone"),
        ],
        incenses: &[
            Slot::Item("minecraft:coal"),
            Slot::Item("minecraft:nether_wart"),
        ],
        outcome: Outcome::Entity("minecraft:enderman"),
    },
    Ritual {
        id: "summoning/pig",
        effect: Effect::Summoning,
        level: 1,
        ingredients: &[
            Slot::Item("minecraft:porkchop"),
            Slot::Item("minecraft:porkchop"),
            Slot::Item("minecraft:bone"),
        ],
        incenses: &[
            Slot::Item("minecraft:wheat_seeds"),
            Slot::Item("minecraft:nether_wart"),
        ],
        outcome: Outcome::Entity("minecraft:pig"),
    },
    Ritual {
        id: "summoning/rabbit",
        effect: Effect::Summoning,
        level: 1,
        ingredients: &[
            Slot::Item("minecraft:rabbit"),
            Slot::Item("minecraft:rabbit_hide"),
            Slot::Item("minecraft:bone"),
        ],
        incenses: &[
            Slot::Item("minecraft:wheat_seeds"),
            Slot::Item("minecraft:nether_wart"),
        ],
        outcome: Outcome::Entity("minecraft:rabbit"),
    },
    Ritual {
        id: "summoning/sheep",
        effect: Effect::Summoning,
        level: 1,
        ingredients: &[
            Slot::Item("minecraft:mutton"),
            Slot::Tag("minecraft:wool"),
            Slot::Item("minecraft:bone"),
        ],
        incenses: &[
            Slot::Item("minecraft:wheat_seeds"),
            Slot::Item("minecraft:nether_wart"),
        ],
        outcome: Outcome::Entity("minecraft:sheep"),
    },
    Ritual {
        id: "summoning/skeleton",
        effect: Effect::Summoning,
        level: 2,
        ingredients: &[
            Slot::Item("minecraft:arrow"),
            Slot::Item("minecraft:bone"),
            Slot::Item("minecraft:bone"),
        ],
        incenses: &[
            Slot::Item("minecraft:coal"),
            Slot::Item("minecraft:nether_wart"),
        ],
        outcome: Outcome::Entity("minecraft:skeleton"),
    },
    Ritual {
        id: "summoning/slime",
        effect: Effect::Summoning,
        level: 2,
        ingredients: &[
            Slot::Item("minecraft:slime_ball"),
            Slot::Item("minecraft:slime_ball"),
            Slot::Item("minecraft:slime_ball"),
        ],
        incenses: &[
            Slot::Item("minecraft:coal"),
            Slot::Item("minecraft:nether_wart"),
        ],
        outcome: Outcome::Entity("minecraft:slime"),
    },
    Ritual {
        id: "summoning/spider",
        effect: Effect::Summoning,
        level: 2,
        ingredients: &[
            Slot::Item("minecraft:string"),
            Slot::Item("minecraft:spider_eye"),
            Slot::Item("minecraft:bone"),
        ],
        incenses: &[
            Slot::Item("minecraft:coal"),
            Slot::Item("minecraft:nether_wart"),
        ],
        outcome: Outcome::Entity("minecraft:spider"),
    },
    Ritual {
        id: "summoning/zombie",
        effect: Effect::Summoning,
        level: 2,
        ingredients: &[
            Slot::Item("minecraft:rotten_flesh"),
            Slot::Item("minecraft:rotten_flesh"),
            Slot::Item("minecraft:bone"),
        ],
        incenses: &[
            Slot::Item("minecraft:coal"),
            Slot::Item("minecraft:nether_wart"),
        ],
        outcome: Outcome::Entity("minecraft:zombie"),
    },
    Ritual {
        id: "time_shift",
        effect: Effect::TimeShift,
        level: 1,
        ingredients: &[
            Slot::Item("minecraft:clock"),
            Slot::Item("minecraft:iron_ingot"),
        ],
        incenses: &[Slot::Item("minecraft:clock")],
        outcome: Outcome::None,
    },
    // flare is excluded (no ignite helper at the pin); mass_breeding and the
    // item-gated crafting recipes are excluded as the doc comment says.
];

/// The incense the time-shift ritual counts.
pub const CLOCK: &str = "minecraft:clock";

/// Whether `stacks` (the non-empty ids) are exactly `slots`, order-free, one
/// stack per slot: `RootsUtil.matchesIngredients`, which refuses a different
/// count first and then takes one matching stack per ingredient.
#[must_use]
pub fn slots_match(stacks: &[&str], slots: &[Slot], tag: impl Fn(&str, &str) -> bool) -> bool {
    if stacks.len() != slots.len() {
        return false;
    }
    let mut pool: Vec<&str> = stacks.to_vec();
    slots.iter().all(|slot| {
        let Some(at) = pool.iter().position(|id| accepts(slot, id, &tag)) else {
            return false;
        };
        pool.remove(at);
        true
    })
}

/// Whether one stack fills one recipe slot.
fn accepts(slot: &Slot, id: &str, tag: &impl Fn(&str, &str) -> bool) -> bool {
    match *slot {
        Slot::Item(wanted) => wanted == id,
        Slot::Tag(name) => tag(name, id),
    }
}

/// The incense the braziers around an altar hold, as the jar reads them
/// (`RitualRecipe.incenseMatches` collects `BrazierBlockEntity.getHeldItem`
/// from every brazier in range): every non-empty stack, in any brazier, lit or
/// not. An empty brazier contributes nothing — it is skipped, never matched as
/// `""`, so a burning-but-empty brazier cannot block the next ritual.
#[must_use]
pub fn incense_slots<'a>(held: impl IntoIterator<Item = &'a str>) -> Vec<&'a str> {
    held.into_iter().filter(|id| !id.is_empty()).collect()
}

/// What an empty-hand click on a brazier does (`BrazierBlockEntity.activate`).
///
/// The jar reads three facts - whether it burns, whether its one slot holds an
/// incense, and whether the player sneaks - and every branch is one of these.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BrazierAction {
    /// Holds an incense, not burning, no sneak: the incense is dropped back.
    Drop,
    /// Holds an incense, not burning, sneaking: only its name is shown.
    Inspect,
    /// Burning, sneaking: the flame goes out and the incense stays.
    Extinguish,
    /// Burning without a sneak, or an empty slot: the jar passes.
    Nothing,
}

/// The jar's empty-hand branches, in its order: the held-item ones first,
/// only while it is not burning, then the burning one.
#[must_use]
pub fn brazier_empty_hand(burning: bool, has_item: bool, sneaking: bool) -> BrazierAction {
    if !burning {
        return match (has_item, sneaking) {
            (true, true) => BrazierAction::Inspect,
            (true, false) => BrazierAction::Drop,
            (false, _) => BrazierAction::Nothing,
        };
    }
    if sneaking {
        BrazierAction::Extinguish
    } else {
        BrazierAction::Nothing
    }
}

/// The first ritual whose ingredients are `stacks`
/// (`RitualRegistry.findMatchingByIngredients`, which takes the recipe manager's
/// first match).
#[must_use]
pub fn ritual_for(stacks: &[&str], tag: impl Fn(&str, &str) -> bool) -> Option<&'static Ritual> {
    RITUALS
        .iter()
        .find(|ritual| slots_match(stacks, ritual.ingredients, &tag))
}

/// The ritual a running altar saved, by its id.
#[must_use]
pub fn ritual_by_id(id: &str) -> Option<&'static Ritual> {
    RITUALS.iter().find(|ritual| ritual.id == id)
}

/// Whether the incenses the burning braziers hold fit `ritual`.
///
/// Most rituals match the recipe's incense list exactly. The time-shift ritual
/// is special (`RitualTimeShift.incenseMatches`): it needs at least one clock,
/// and every extra clock is ignored, because the clocks only decide how far the
/// time moves.
#[must_use]
pub fn incenses_match(
    incenses: &[&str],
    ritual: &Ritual,
    tag: impl Fn(&str, &str) -> bool,
) -> bool {
    if ritual.effect != Effect::TimeShift {
        return slots_match(incenses, ritual.incenses, tag);
    }
    if !incenses.contains(&CLOCK) {
        return false;
    }
    let mut pool: Vec<&str> = incenses.iter().copied().filter(|id| *id != CLOCK).collect();
    pool.push(CLOCK);
    slots_match(&pool, ritual.incenses, tag)
}

/// How many levels of time a time-shift ritual moves: 1000 ticks per clock.
#[must_use]
pub fn time_shift_ticks(incenses: &[&str]) -> i64 {
    i64::try_from(incenses.iter().filter(|id| **id == CLOCK).count()).unwrap_or(0) * 1000
}

/// The day clock every level shares, named by the level that owns it.
pub const DAY_CLOCK: &str = "minecraft:overworld";

/// Where a time-shift ritual moves time: the shared day clock, once, by
/// `time_shift_ticks`.
///
/// `RitualTimeShift.doEffect` adds the shift to `getDayTime()` of **every**
/// server level. The day time is one clock shared by all levels, so that loop
/// moves it once per loaded level (three times on a three-level server) - an
/// upstream defect the port fixes by moving the shared clock exactly once,
/// whatever level the altar stands in.
#[must_use]
pub fn time_shift(incenses: &[&str]) -> Option<(&'static str, i64)> {
    let ticks = time_shift_ticks(incenses);
    (ticks > 0).then_some((DAY_CLOCK, ticks))
}

/// The weather a ritual's effect writes: `RitualCauseRain` starts the rain,
/// `RitualBanishRain` stops it. Every other effect reads the world instead.
#[must_use]
pub fn rain_target(effect: Effect) -> Option<bool> {
    match effect {
        Effect::CauseRain => Some(true),
        Effect::BanishRain => Some(false),
        _ => None,
    }
}

/// The altar's first empty slot, or None when all three hold a stack
/// (`ItemHandlerHelper.insertItem` into a stack-limit-1 handler).
#[must_use]
pub fn altar_slot(slots: &[&str]) -> Option<usize> {
    slots.iter().position(|id| id.is_empty())
}

/// The jar's `RitualSacrifice.potentialDrops`, in its order: every living
/// thing the ritual hurts drops one uniformly picked stack.
pub const SACRIFICE_DROPS: [&str; 19] = [
    "minecraft:wheat_seeds",
    "minecraft:wheat_seeds",
    "minecraft:pumpkin_seeds",
    "minecraft:pumpkin_seeds",
    "minecraft:melon_seeds",
    "minecraft:melon_seeds",
    "minecraft:sugar_cane",
    "minecraft:sugar_cane",
    "minecraft:vine",
    "minecraft:vine",
    "minecraft:poppy",
    "minecraft:blue_orchid",
    "minecraft:allium",
    "minecraft:azure_bluet",
    "minecraft:red_tulip",
    "minecraft:orange_tulip",
    "minecraft:white_tulip",
    "minecraft:pink_tulip",
    "minecraft:lily_pad",
];

/// `RitualSacrifice.doEffect`'s `setHealth(getHealth() - 60)`: sixty health,
/// clamped at zero as vanilla's `setHealth` clamps to the entity's range.
#[must_use]
pub fn sacrifice_hit(health: f32) -> f32 {
    (health - 60.0).max(0.0)
}

/// The box `RitualSacrifice.doEffect` scans: `AABB(pos - 2, pos + 3)`.
#[must_use]
pub fn sacrifice_box(pos: [i32; 3]) -> ([f64; 3], [f64; 3]) {
    let x = f64::from(pos[0]);
    let y = f64::from(pos[1]);
    let z = f64::from(pos[2]);
    ([x - 2.0, y - 2.0, z - 2.0], [x + 3.0, y + 3.0, z + 3.0])
}

/// `RitualLifeDrain`: the health every monster in the box loses, and the
/// total the players in it share as healing.
pub const LIFE_DRAIN_HIT: f32 = 9.0;

/// The box `RitualLifeDrain.doEffect` scans: `AABB(pos - (22, 8, 22),
/// pos + (23, 9, 23))` - 45 x 17 x 45.
#[must_use]
pub fn life_drain_box(pos: [i32; 3]) -> ([f64; 3], [f64; 3]) {
    let x = f64::from(pos[0]);
    let y = f64::from(pos[1]);
    let z = f64::from(pos[2]);
    ([x - 22.0, y - 8.0, z - 22.0], [x + 23.0, y + 9.0, z + 23.0])
}

/// The heal each of `players` players gets from `drained` health:
/// `drained / (players * 2.5)`, and nothing when nobody is there to take it.
#[must_use]
pub fn life_drain_heal(drained: f32, players: usize) -> f32 {
    if players == 0 {
        return 0.0;
    }
    drained / (players as f32 * 2.5)
}

#[cfg(test)]
mod altar_tests {
    use super::*;

    /// The tag resolver the tests use: `minecraft:wool` has two members here,
    /// and nothing else is a tag.
    fn tag(name: &str, id: &str) -> bool {
        name == "minecraft:wool" && (id == "minecraft:white_wool" || id == "minecraft:red_wool")
    }

    #[test]
    fn the_ritual_table_is_the_carried_slice_of_the_jars_recipes() {
        assert_eq!(RITUALS.len(), 26);
        let grow = ritual_by_id("grow").expect("grow is carried");
        assert_eq!(grow.effect, Effect::Grow);
        assert_eq!(grow.level, 0);
        assert_eq!(grow.ingredients.len(), 3);
        assert_eq!(grow.incenses.len(), 4);
        let aesthetic =
            ritual_by_id("crafting/aesthetic_standing_stone").expect("the aesthetic stone");
        assert_eq!(aesthetic.effect, Effect::Crafting);
        assert_eq!(aesthetic.level, 2);
        assert_eq!(
            aesthetic.outcome,
            Outcome::Item("rootsclassic:aesthetic_standing_stone")
        );
        assert_eq!(aesthetic.incenses.len(), 0, "this one needs no brazier");
        let sheep = ritual_by_id("summoning/sheep").expect("sheep");
        assert_eq!(sheep.outcome, Outcome::Entity("minecraft:sheep"));
        assert!(
            sheep.ingredients.contains(&Slot::Tag("minecraft:wool")),
            "the wool tag is the one tag in the carried recipes"
        );
        for excluded in ["flare", "mass_breeding", "imbuer", "crafting/runic_focus"] {
            assert!(
                ritual_by_id(excluded).is_none(),
                "{excluded} is not carried"
            );
        }
        assert_eq!(
            RITUALS
                .iter()
                .filter(|r| r.effect == Effect::Summoning)
                .count(),
            12,
            "every summoning recipe is carried"
        );
    }

    #[test]
    fn an_ingredient_list_matches_only_its_exact_multiset() {
        let slots = [
            Slot::Item("minecraft:redstone"),
            Slot::Item("minecraft:bone_meal"),
            Slot::Item("rootsclassic:verdant_sprig"),
        ];
        assert!(slots_match(
            &[
                "rootsclassic:verdant_sprig",
                "minecraft:redstone",
                "minecraft:bone_meal"
            ],
            &slots,
            tag
        ));
        assert!(!slots_match(
            &["minecraft:redstone", "minecraft:bone_meal"],
            &slots,
            tag
        ));
        assert!(!slots_match(
            &[
                "minecraft:redstone",
                "minecraft:bone_meal",
                "rootsclassic:verdant_sprig",
                "minecraft:stick"
            ],
            &slots,
            tag
        ));
        assert!(!slots_match(
            &[
                "minecraft:redstone",
                "minecraft:redstone",
                "minecraft:bone_meal"
            ],
            &slots,
            tag
        ));
        assert!(
            !slots_match(
                &["minecraft:white_wool"],
                &[Slot::Tag("minecraft:wool")],
                |_, _| false
            ),
            "a tag with no resolver matches nothing"
        );
        assert!(slots_match(
            &["minecraft:white_wool"],
            &[Slot::Tag("minecraft:wool")],
            tag
        ));
    }

    #[test]
    fn the_first_matching_ritual_is_chosen() {
        let found = ritual_for(
            &[
                "minecraft:redstone",
                "rootsclassic:verdant_sprig",
                "minecraft:bone_meal",
            ],
            tag,
        )
        .expect("the grow ritual");
        assert_eq!(found.id, "grow");
        assert_eq!(
            ritual_for(&["minecraft:stone"], tag).map(|r| r.id),
            None,
            "an unknown combination starts nothing"
        );
    }

    #[test]
    fn the_pattern_is_empty_for_level_zero_and_the_two_rings_above() {
        assert_eq!(pillars(0).len(), 0);
        assert_eq!(pillars(1).len(), 8);
        assert_eq!(pillars(2).len(), 12);
        assert!(
            pillars(1)
                .iter()
                .all(|p| p.stone == PillarStone::Mundane && p.offset[1] == 0)
        );
        assert_eq!(
            pillars(2)
                .iter()
                .filter(|p| p.stone == PillarStone::Attuned)
                .count(),
            4
        );
        assert_eq!(
            pillars(2)[8..],
            [
                Pillar {
                    offset: [5, 1, 0],
                    stone: PillarStone::Attuned
                },
                Pillar {
                    offset: [-5, 1, 0],
                    stone: PillarStone::Attuned
                },
                Pillar {
                    offset: [0, 1, 5],
                    stone: PillarStone::Attuned
                },
                Pillar {
                    offset: [0, 1, -5],
                    stone: PillarStone::Attuned
                },
            ]
        );
    }

    #[test]
    fn the_time_shift_ritual_counts_clocks_and_ignores_extras() {
        let ritual = ritual_by_id("time_shift").expect("time shift");
        assert!(!incenses_match(&[], ritual, tag), "no clock: refused");
        assert!(incenses_match(&[CLOCK], ritual, tag));
        assert!(
            incenses_match(&[CLOCK, CLOCK], ritual, tag),
            "a second clock is ignored"
        );
        assert!(!incenses_match(&["minecraft:wheat"], ritual, tag));
        assert_eq!(time_shift_ticks(&[CLOCK, CLOCK]), 2000);
        let grow = ritual_by_id("grow").expect("grow");
        assert!(!incenses_match(&[CLOCK], grow, tag));
    }

    #[test]
    fn the_time_shift_moves_the_shared_day_clock_once() {
        assert_eq!(time_shift(&[]), None, "no clock: no shift");
        assert_eq!(time_shift(&["minecraft:wheat"]), None, "not a clock");
        assert_eq!(
            time_shift(&[CLOCK]),
            Some(("minecraft:overworld", 1000)),
            "one clock moves the shared day clock 1000"
        );
        assert_eq!(
            time_shift(&[CLOCK, CLOCK]),
            Some(("minecraft:overworld", 2000)),
            "two clocks move it 2000, still once and on the one shared clock"
        );
    }

    #[test]
    fn empty_braziers_are_not_incense() {
        let held = ["", "minecraft:wheat_seeds", "", "minecraft:nether_wart"];
        assert_eq!(
            incense_slots(held),
            ["minecraft:wheat_seeds", "minecraft:nether_wart"],
            "an empty (burning) brazier is skipped, never matched as an empty id"
        );
        let chicken = ritual_by_id("summoning/chicken").expect("chicken");
        assert!(incenses_match(&incense_slots(held), chicken, tag));
        assert!(
            !incenses_match(&held, chicken, tag),
            "the raw list with the empty ids does not match, which is the defect"
        );
    }

    #[test]
    fn the_altar_takes_the_first_free_slot_and_refuses_when_full() {
        assert_eq!(altar_slot(&["", "", ""]), Some(0));
        assert_eq!(altar_slot(&["minecraft:stone", "", ""]), Some(1));
        assert_eq!(
            altar_slot(&["minecraft:stone", "minecraft:dirt", "minecraft:poppy"]),
            None
        );
    }

    #[test]
    fn only_the_rain_rituals_write_the_weather() {
        assert_eq!(
            rain_target(Effect::CauseRain),
            Some(true),
            "cause_rain starts the rain"
        );
        assert_eq!(
            rain_target(Effect::BanishRain),
            Some(false),
            "banish_rain stops it"
        );
        for effect in [
            Effect::Crafting,
            Effect::Grow,
            Effect::Summoning,
            Effect::LifeDrain,
            Effect::Sacrifice,
            Effect::TimeShift,
        ] {
            assert_eq!(
                rain_target(effect),
                None,
                "{effect:?} reads the world, it never writes the weather"
            );
        }
    }
}

#[cfg(test)]
mod sacrifice_tests {
    use super::*;

    #[test]
    fn the_sacrifice_drop_table_is_the_jars_nineteen_stacks() {
        assert_eq!(SACRIFICE_DROPS.len(), 19, "the jar lists nineteen stacks");
        let wheat = SACRIFICE_DROPS
            .iter()
            .filter(|id| **id == "minecraft:wheat_seeds")
            .count();
        assert_eq!(wheat, 2, "two wheat seed entries");
        assert_eq!(SACRIFICE_DROPS[18], "minecraft:lily_pad", "the lily pad");
    }

    #[test]
    fn a_sacrifice_hit_takes_sixty_health_and_stops_at_zero() {
        assert_eq!(sacrifice_hit(10.0), 0.0, "a full-health cow is killed");
        assert_eq!(sacrifice_hit(100.0), 40.0);
        assert_eq!(sacrifice_hit(0.0), 0.0, "a dead body never goes negative");
    }

    #[test]
    fn the_sacrifice_box_is_the_jars_five_block_cube() {
        let (min, max) = sacrifice_box([10, 20, 30]);
        assert_eq!(min, [8.0, 18.0, 28.0], "pos - 2");
        assert_eq!(max, [13.0, 23.0, 33.0], "pos + 3");
    }
}

#[cfg(test)]
mod life_drain_tests {
    use super::*;

    #[test]
    fn the_life_drain_box_is_the_jars_forty_five_by_seventeen() {
        let (min, max) = life_drain_box([10, 20, 30]);
        assert_eq!(min, [-12.0, 12.0, 8.0], "pos - (22, 8, 22)");
        assert_eq!(max, [33.0, 29.0, 53.0], "pos + (23, 9, 23)");
        assert_eq!(max[0] - min[0], 45.0, "45 wide");
        assert_eq!(max[1] - min[1], 17.0, "17 tall");
        assert_eq!(max[2] - min[2], 45.0, "45 deep");
    }

    #[test]
    fn the_life_drain_heal_splits_the_drained_health_over_the_players_in_the_box() {
        assert_eq!(LIFE_DRAIN_HIT, 9.0, "the jar hurts each monster for 9");
        assert_eq!(life_drain_heal(LIFE_DRAIN_HIT, 1), 3.6, "9 / (1 x 2.5)");
        assert_eq!(life_drain_heal(9.0, 2), 1.8, "the same drain, two players");
        assert_eq!(life_drain_heal(18.0, 2), 3.6, "two zombies, two players");
        assert_eq!(
            life_drain_heal(0.0, 1),
            0.0,
            "nothing drained, nothing healed"
        );
        assert_eq!(
            life_drain_heal(9.0, 0),
            0.0,
            "no player in the box, no heal"
        );
    }
}

#[cfg(test)]
mod brazier_tests {
    use super::*;

    #[test]
    fn a_brazier_empty_hand_follows_the_jars_four_branches() {
        // Not burning, one incense: a plain click takes it back, a sneak one
        // only shows its name (`BrazierBlockEntity.activate`'s first branch).
        assert_eq!(brazier_empty_hand(false, true, false), BrazierAction::Drop);
        assert_eq!(
            brazier_empty_hand(false, true, true),
            BrazierAction::Inspect
        );
        // Nothing held: the jar passes, sneaking or not.
        assert_eq!(
            brazier_empty_hand(false, false, false),
            BrazierAction::Nothing
        );
        assert_eq!(
            brazier_empty_hand(false, false, true),
            BrazierAction::Nothing
        );
        // Burning: only a sneak click acts, and it only puts the flame out.
        assert_eq!(
            brazier_empty_hand(true, true, false),
            BrazierAction::Nothing
        );
        assert_eq!(
            brazier_empty_hand(true, true, true),
            BrazierAction::Extinguish
        );
        assert_eq!(
            brazier_empty_hand(true, false, true),
            BrazierAction::Extinguish
        );
    }
}

// ---------------------------------------------------------------------------
// Slice 12 - the staves, the mana and the imbuer.

/// `ManaAttachment`'s starting value and maximum: 40 mana.
pub const MANA_MAX: f32 = 40.0;
/// `ComponentSpellsEvent.TICKS_PER_MANA_REGEN`: one mana every five ticks.
pub const MANA_REGEN_TICKS: i32 = 5;
/// `StaffItem.RANGE`: the cast point is three blocks along the look vector.
pub const CAST_RANGE: f64 = 3.0;
/// `StaffItem.SIZE_BASE`: the spell box's half-size before the size modifier.
pub const SPELL_SIZE_BASE: f64 = 3.0;
/// `StaffItem.SIZE_PER_LEVEL`: each size modifier adds this much half-size.
pub const SPELL_SIZE_PER_LEVEL: f64 = 2.0;
/// `StaffItem.getUseDuration`: held like a bow, for an hour at most.
pub const STAFF_USE_DURATION: i32 = 72000;
/// `StaffItem.releaseUsing`'s `timeLeft < (72000 - 12)`: a shorter click casts nothing.
pub const STAFF_CHARGE_TICKS: i32 = 12;
/// The two slots of the Imbuer's inventory: the wooden rod and the spell powder.
pub const IMBUER_SLOTS: usize = 2;
/// `ImbuerBlockEntity.serverTick`'s `progress > 40`: the staff is made on the 41st tick.
pub const IMBUE_LIMIT: u32 = 40;

/// One spell, as a staff's `custom_data` carries it (`SpellData`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Spell {
    /// The component's effect id (`rootsclassic:allium`).
    pub effect: String,
    /// The glowstone count: how strong the spell is.
    pub potency: i32,
    /// The redstone count: how much the mana cost is divided.
    pub efficiency: i32,
    /// The gunpowder count: how wide the spell's box is.
    pub size: i32,
}

/// The mana cost of every component, from its `super(item, cost)` constructor,
/// by the effect id the component recipe's powder names.
pub const SPELL_COSTS: [(&str, f32); 22] = [
    ("rootsclassic:allium", 8.0),
    ("rootsclassic:apple", 16.0),
    ("rootsclassic:azure_bluet", 6.0),
    ("rootsclassic:blue_orchid", 14.0),
    ("rootsclassic:chorus", 12.0),
    ("rootsclassic:dandelion", 8.0),
    ("rootsclassic:flare_orchid", 36.0),
    ("rootsclassic:lilac", 14.0),
    ("rootsclassic:lily_pad", 8.0),
    ("rootsclassic:midnight_bloom", 36.0),
    ("rootsclassic:nether_wart", 10.0),
    ("rootsclassic:orange_tulip", 20.0),
    ("rootsclassic:oxeye_daisy", 14.0),
    ("rootsclassic:peony", 24.0),
    ("rootsclassic:pink_tulip", 10.0),
    ("rootsclassic:poisonous_potato", 24.0),
    ("rootsclassic:poppy", 8.0),
    ("rootsclassic:radiant_daisy", 24.0),
    ("rootsclassic:red_tulip", 6.0),
    ("rootsclassic:rose_bush", 14.0),
    ("rootsclassic:sunflower", 16.0),
    ("rootsclassic:white_tulip", 10.0),
];

/// The base mana cost of a spell effect, if it is one of the jar's components.
#[must_use]
pub fn spell_cost(effect: &str) -> Option<f32> {
    SPELL_COSTS
        .iter()
        .find(|(name, _)| *name == effect)
        .map(|(_, cost)| *cost)
}

/// `ComponentBase.getManaCost() / (efficiency + 1)`: the efficiency modifier
/// divides the cost.
#[must_use]
pub fn mana_cost(base: f32, efficiency: i32) -> f32 {
    base / (efficiency as f32 + 1.0)
}

/// `ManaAttachment.setMana(mana - cost)` when `mana >= cost`, clamped to
/// `0..=max`; `None` is the refused cast (no mana is spent).
#[must_use]
pub fn spend(mana: f32, max: f32, cost: f32) -> Option<f32> {
    if mana < cost {
        return None;
    }
    Some((mana - cost).clamp(0.0, max))
}

/// One regeneration step, `setMana(mana + 1)`: clamped at the maximum.
#[must_use]
pub fn regen(mana: f32, max: f32) -> f32 {
    (mana + 1.0).min(max)
}

/// `entity.tickCount % TICKS_PER_MANA_REGEN == 0` (the level's game time has
/// the same five-tick phase and is readable for players too).
#[must_use]
pub fn regen_due(tick_count: i64) -> bool {
    tick_count % i64::from(MANA_REGEN_TICKS) == 0
}

/// `SIZE_BASE + SIZE_PER_LEVEL * size`: the spell box's half-size.
#[must_use]
pub fn spell_size(size: i32) -> f64 {
    SPELL_SIZE_BASE + SPELL_SIZE_PER_LEVEL * f64::from(size)
}

/// The AABB a spell fills: `pos ± size`.
#[must_use]
pub fn spell_box(center: [f64; 3], size: f64) -> ([f64; 3], [f64; 3]) {
    (
        [center[0] - size, center[1] - size, center[2] - size],
        [center[0] + size, center[1] + size, center[2] + size],
    )
}

/// The point a cast starts at: `caster + RANGE * look`.
#[must_use]
pub fn cast_point(at: [f64; 3], look: [f64; 3]) -> [f64; 3] {
    [
        at[0] + CAST_RANGE * look[0],
        at[1] + CAST_RANGE * look[1],
        at[2] + CAST_RANGE * look[2],
    ]
}

/// `(int) (5 + 2 * potency)`: the allium spell's damage.
#[must_use]
pub fn allium_damage(potency: i32) -> f32 {
    5.0 + 2.0 * potency as f32
}

/// `1.0 + 0.5 * potency`: the vulnerability the allium leaves on its targets.
#[must_use]
pub fn allium_vulnerability(potency: i32) -> f64 {
    1.0 + 0.5 * f64::from(potency)
}

/// `(int) (9 + 2 * potency)`: the rose spell's damage.
#[must_use]
pub fn rose_damage(potency: i32) -> f32 {
    9.0 + 2.0 * potency as f32
}

/// `2.0 + potency`: the thorns the rose leaves on its targets.
#[must_use]
pub fn rose_thorns(potency: i32) -> f32 {
    2.0 + potency as f32
}

/// `(int) (5 + 3 * potency)`: the nether wart spell's damage.
#[must_use]
pub fn nether_wart_damage(potency: i32) -> f32 {
    5.0 + 3.0 * potency as f32
}

/// `igniteForSeconds((int) (4 + 3 * potency))`: the seconds the nether wart
/// spell burns its targets (x20 for fire ticks).
#[must_use]
pub fn nether_wart_fire_seconds(potency: i32) -> i32 {
    4 + 3 * potency
}

/// The `disablePVP` rule the damaging components share (the jar repeats the
/// same check in each of them): a player target is skipped only when the
/// config forbids hitting players; every other living entity is always hit.
#[must_use]
pub fn pvp_targets(is_player: bool, disable_pvp: bool) -> bool {
    !(is_player && disable_pvp)
}

/// `ComponentDandelion.doEffect`'s velocity: the caster's look vector on x and
/// z, with the y replaced by `1.0` at potency 0 and `1.0 + 0.5 * potency` above
/// it (the jar casts that y to a float; the look's own pitch is never kept).
#[must_use]
pub fn dandelion_velocity(look: [f64; 3], potency: i32) -> [f64; 3] {
    let lift = if potency == 0 {
        1.0
    } else {
        1.0 + 0.5 * f64::from(potency)
    };
    [look[0], lift, look[2]]
}

/// `ComponentChorus.doEffect`'s destination: the caster is moved to
/// `pos + look * (8.0 + 8.0 * potency)` (the jar's `setPos`, so the motion and
/// everything else are kept). The look is used as given - it is the caster's
/// own unit look vector, never normalized here.
#[must_use]
pub fn chorus_target(position: [f64; 3], look: [f64; 3], potency: i32) -> [f64; 3] {
    let distance = 8.0 + 8.0 * f64::from(potency);
    [
        position[0] + look[0] * distance,
        position[1] + look[1] * distance,
        position[2] + look[2] * distance,
    ]
}

/// The `TallFlowerBlock`s of 26.3, by id: the peony's own family, which the
/// `minecraft:small_flowers` tag does not hold.
pub const TALL_FLOWERS: [&str; 5] = [
    "minecraft:lilac",
    "minecraft:peony",
    "minecraft:pitcher_plant",
    "minecraft:rose_bush",
    "minecraft:sunflower",
];

/// The `DoublePlantBlock`s that are not tall flowers: 26.3's tall grass and
/// large fern.
pub const DOUBLE_PLANTS: [&str; 2] = ["minecraft:large_fern", "minecraft:tall_grass"];

/// `ComponentLilac`: the ray's reach in blocks, `4 + 2 * size` (the staff's
/// gunpowder count widens the box, so it also lengthens this ray). The jar
/// loops `reach * 10` samples of [`RAY_STEP`].
#[must_use]
pub fn lilac_reach(size: i32) -> u32 {
    u32::try_from(4 + 2 * size).unwrap_or(1)
}

/// `random.nextInt(5 - potency)`: the lilac's roll bound. The jar throws at
/// potency 5 or more (`nextInt` needs a positive bound); the mortar's capacity
/// caps potency at 3, and one is the smallest legal bound.
#[must_use]
pub fn lilac_bound(potency: i32) -> i32 {
    (5 - potency).max(1)
}

/// `random.nextInt(5 - potency) < 2`: whether the lilac grows the block. Two of
/// five rolls at potency 0, and every roll at potency 3 or more.
#[must_use]
pub fn lilac_grows(roll: i32) -> bool {
    roll < 2
}

/// Whether `ComponentPeony.castingAction` counts the block: it is a
/// `FlowerBlock` (`small_flower`, read from the `minecraft:small_flowers` tag),
/// a `TallFlowerBlock` or a `DoublePlantBlock`.
#[must_use]
pub fn peony_counts(id: &str, small_flower: bool) -> bool {
    small_flower || TALL_FLOWERS.contains(&id) || DOUBLE_PLANTS.contains(&id)
}

/// `castingAction`'s scan box in block coordinates: `x2, z2` in `-5..5` and
/// `y2` in `-1..2` around the caster's block position - 10x10x3, maximum
/// inclusive (the jar's `for (x2 = -range; x2 < range; x2++)`).
#[must_use]
pub fn peony_box(origin: [i32; 3]) -> ([i32; 3], [i32; 3]) {
    (
        [origin[0] - 5, origin[1] - 1, origin[2] - 5],
        [origin[0] + 4, origin[1] + 1, origin[2] + 4],
    )
}

/// `ComponentPeony.doEffect`'s heal: `pos.size() / 2 + 2 * potency`, the
/// count halved with the jar's integer division.
#[must_use]
pub fn peony_heal(collected: usize, potency: i32) -> f32 {
    (collected / 2) as f32 + 2.0 * potency as f32
}

/// `StaffItem.createData`: `staffUsesBasic + staffUsesEfficiency * efficiency`.
#[must_use]
pub fn staff_uses(basic: i32, per_efficiency: i32, efficiency: i32) -> i32 {
    basic + per_efficiency * efficiency
}

/// `ComponentApple.doEffect`'s swap table: every bad effect the jar turns
/// into its good counterpart, by full effect id (poison and wither both
/// become regeneration, blindness and nausea both night vision).
pub const APPLE_SWAPS: [(&str, &str); 8] = [
    ("minecraft:slowness", "minecraft:speed"),
    ("minecraft:mining_fatigue", "minecraft:haste"),
    ("minecraft:poison", "minecraft:regeneration"),
    ("minecraft:wither", "minecraft:regeneration"),
    ("minecraft:blindness", "minecraft:night_vision"),
    ("minecraft:nausea", "minecraft:night_vision"),
    ("minecraft:hunger", "minecraft:saturation"),
    ("minecraft:weakness", "minecraft:strength"),
];

/// One effect the apple turns: its good counterpart and the amplifier it comes
/// back with (`effect.getAmplifier() + (int) potency`). The duration is not part
/// of the rule - the jar re-adds the effect with the same duration - and `None`
/// is an effect with no counterpart, which the clear-all drops.
#[must_use]
pub fn apple_effect(effect: &str, amplifier: i32, potency: i32) -> Option<(&'static str, i32)> {
    APPLE_SWAPS
        .iter()
        .find(|(bad, _)| *bad == effect)
        .map(|(_, good)| (*good, amplifier + potency))
}

/// `ComponentSunflower.doEffect`: the damage one target takes, per target.
///
/// The jar keeps one `damageDealt` across the whole target list and deals the
/// running total to every later target too (the second cow takes the first
/// one's share), and an undead target is hurt twice - once with the spell's
/// fire attack and once with `inFire`. Each target takes only its own share
/// here: an undead one `5 + 4 * potency`, any other `3 + 2 * potency` (an
/// upstream defect fixed, like the sacrifice's first-enemy bug).
#[must_use]
pub fn sunflower_damage(potency: i32, undead: bool) -> f32 {
    if undead {
        5.0 + 4.0 * potency as f32
    } else {
        3.0 + 2.0 * potency as f32
    }
}

/// `ComponentSunflower`: the seconds an undead target burns - the jar ignites
/// it for its own damage, `5 + 4 * potency` (x20 for fire ticks).
#[must_use]
pub fn sunflower_fire_seconds(potency: i32) -> i32 {
    5 + 4 * potency
}

/// `POTION_DURATION`: how long the sunflower's weakness and slowness last.
pub const SUNFLOWER_POTION_DURATION: i32 = 15;

/// `new MobEffectInstance(..., POTION_DURATION, 2 + (int) potency)`: the
/// amplifier both the weakness and the slowness come with.
#[must_use]
pub fn sunflower_amplifier(potency: i32) -> i32 {
    2 + potency
}

/// `ComponentAzureBluet.destroyBlockSafe`'s tier: `2 + potency`, compared
/// against the vanilla tool tiers (iron up to 2, diamond at 3, netherite above).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AzureTier {
    /// `Tiers.IRON`: a potency of 0 or less.
    Iron,
    /// `Tiers.DIAMOND`: potency 1.
    Diamond,
    /// `Tiers.NETHERITE`: potency 2 and above.
    Netherite,
}

impl AzureTier {
    /// `Tier.getIncorrectBlocksForDrops()`: the tag of blocks this tier cannot
    /// drop, read from the game's merged block tags.
    #[must_use]
    pub fn incorrect_tag(self) -> &'static str {
        match self {
            Self::Iron => "minecraft:incorrect_for_iron_tool",
            Self::Diamond => "minecraft:incorrect_for_diamond_tool",
            Self::Netherite => "minecraft:incorrect_for_netherite_tool",
        }
    }
}

/// `ComponentAzureBluet`: `2 + potency` mapped to the three tiers it knows.
#[must_use]
pub fn azure_tier(potency: i32) -> AzureTier {
    match 2 + potency {
        3 => AzureTier::Diamond,
        tier if tier > 3 => AzureTier::Netherite,
        _ => AzureTier::Iron,
    }
}

/// `!state.is(tier.getIncorrectBlocksForDrops()) && state.getDestroySpeed(...) != -1`:
/// whether a cast may destroy the block. An unreadable speed never destroys.
#[must_use]
pub fn azure_destroys(incorrect: bool, destroy_speed: Option<f32>) -> bool {
    !incorrect && destroy_speed.is_some_and(|speed| speed != -1.0)
}

/// `ComponentAzureBluet`: the ray's reach in blocks, `4 + 2 * size` (the same
/// `RootsUtil.getRayTrace` the lilac asks).
#[must_use]
pub fn azure_reach(size: i32) -> u32 {
    u32::try_from(4 + 2 * size).unwrap_or(1)
}

/// The six neighbours `ComponentAzureBluet.doEffect` tries, each on its own
/// `nextBoolean()` draw, in the jar's order: above, below, east, west, north,
/// south.
pub const AZURE_NEIGHBOURS: [[i32; 3]; 6] = [
    [0, 1, 0],
    [0, -1, 0],
    [1, 0, 0],
    [-1, 0, 0],
    [0, 0, -1],
    [0, 0, 1],
];

/// One tick of the Imbuer: the progress after it and whether the staff is made.
/// `ImbuerBlockEntity.serverTick` rises only while both slots hold an item and
/// crafts once the progress passes [`IMBUE_LIMIT`].
#[must_use]
pub fn imbue(progress: u32, has_rod: bool, has_powder: bool) -> (u32, bool) {
    if !(has_rod && has_powder) {
        return (progress, false);
    }
    let next = progress + 1;
    if next > IMBUE_LIMIT {
        (0, true)
    } else {
        (next, false)
    }
}

/// `ComponentWhiteTulip.doEffect`: `(int) (5 + 3 * potency)`, the damage of
/// its slowness-carrying hit.
#[must_use]
pub fn white_tulip_damage(potency: i32) -> f32 {
    5.0 + 3.0 * potency as f32
}

/// `ComponentWhiteTulip.doEffect`: `200 + 100 * potency` ticks of slowness,
/// applied at amplifier `potency`.
#[must_use]
pub fn white_tulip_slowness_ticks(potency: i32) -> i32 {
    200 + 100 * potency
}

/// `ComponentBlueOrchid.doEffect`'s block family: the aimed block is soil when
/// it is grass or gravel, or in one of the three vanilla tags the jar tests
/// (`#minecraft:base_stone_overworld`, `#minecraft:dirt`, `#minecraft:sand`).
#[must_use]
pub fn blue_orchid_soil(id: &str, base_stone: bool, dirt: bool, sand: bool) -> bool {
    matches!(id, "minecraft:grass_block" | "minecraft:gravel") || base_stone || dirt || sand
}

/// `ComponentBlueOrchid.doEffect`: the vertical motion every target gets,
/// `0.65 + nextDouble() + 0.25 * potency`. The jar's `push(0, 3, 0)` before it
/// is overwritten on y, so only the old x/z survive.
#[must_use]
pub fn blue_orchid_lift(potency: i32, roll: f64) -> f64 {
    0.65 + roll + 0.25 * f64::from(potency)
}

/// `ComponentBlueOrchid`: the ray's reach in blocks, `4 + 2 * size`. The size
/// the jar passes to `doEffect` is `SIZE_BASE + SIZE_PER_LEVEL * size`.
#[must_use]
pub fn blue_orchid_reach(size: i32) -> u32 {
    u32::try_from(4 + 2 * size).unwrap_or(1)
}

/// `ComponentBlueOrchid.doEffect`'s decoration around the aimed block: the
/// offset from it and the bound of its `nextInt` draw (`None` is set with no
/// draw), in the jar's own draw order.
pub const BLUE_ORCHID_DECOR: [([i32; 3], Option<i32>); 14] = [
    ([-1, 2, -1], Some(3)),
    ([1, 2, 1], Some(3)),
    ([1, 2, -1], Some(3)),
    ([-1, 2, 1], Some(3)),
    ([-1, 1, 0], Some(1)),
    ([1, 1, 0], Some(1)),
    ([0, 1, -1], Some(1)),
    ([0, 1, 1], Some(1)),
    ([0, 2, 0], None),
    ([-1, 2, 0], Some(3)),
    ([1, 2, 0], Some(3)),
    ([0, 2, -1], Some(3)),
    ([0, 2, 1], Some(3)),
    ([0, 3, 0], None),
];

// ---------------------------------------------------------------------------
// Slice 23 - the pink tulip component.
//
// Upstream: `component/components/ComponentPinkTulip`. A cast hurts every
// living target in the spell box but the caster for `3 + 2 * potency` and heals
// the caster `targets.size() * (1 + 0.5 * potency)` - inside the target loop in
// the jar, so N targets heal N times the N-target amount. The port applies the
// jar's amount once (an upstream defect fixed, like the sacrifice's
// first-enemy bug and the sunflower's running total).

/// `(int) (3 + 2 * potency)`: the pink tulip spell's damage per target.
#[must_use]
pub fn pink_tulip_damage(potency: i32) -> f32 {
    3.0 + 2.0 * potency as f32
}

/// `targets.size() * (1.0 + 0.5 * potency)`: the heal the pink tulip gives its
/// caster, once per cast in this port (the jar heals it once per target).
#[must_use]
pub fn pink_tulip_heal(targets: usize, potency: i32) -> f32 {
    targets as f32 * (1.0 + 0.5 * potency as f32)
}

// ---------------------------------------------------------------------------
// Slice 24 - the lily pad component.
//
// Upstream: `component/components/ComponentLilyPad`. A cast ray-traces
// `4 + 2 * (int) size` blocks and writes `minecraft:water[level=15]` at the
// aimed block's above position and at its west/east/north/south neighbours
// wherever the block there `canBeReplaced(Fluids.WATER)`.

/// `ComponentLilyPad`: the ray's reach in blocks, `4 + 2 * size` (the same
/// `RootsUtil.getRayTrace` the lilac, the azure bluet and the blue orchid ask).
/// The size the jar passes to `doEffect` is `SIZE_BASE + SIZE_PER_LEVEL * size`.
#[must_use]
pub fn lily_pad_reach(size: i32) -> u32 {
    u32::try_from(4 + 2 * size).unwrap_or(1)
}

/// The five positions `ComponentLilyPad.doEffect` tries, in the jar's order,
/// as offsets from the aimed block: above it, then the four horizontal
/// neighbours of that position (west, east, north, south).
pub const LILY_PAD_OFFSETS: [[i32; 3]; 5] =
    [[0, 1, 0], [-1, 1, 0], [1, 1, 0], [0, 1, -1], [0, 1, 1]];

/// The state the jar writes: `Blocks.WATER.defaultBlockState()
/// .setValue(LiquidBlock.LEVEL, 15)`.
pub const LILY_PAD_WATER: &str = "minecraft:water[level=15]";

/// `BlockState.canBeReplaced(Fluids.WATER)` as the host answers it: only a
/// definite yes writes; an unavailable read never does (the conservative
/// reading the azure bluet and the blue orchid use).
#[must_use]
pub fn lily_pad_replaces(can_be_replaced: Option<bool>) -> bool {
    can_be_replaced == Some(true)
}

// ---------------------------------------------------------------------------
// Slice 25 - the radiant daisy component.
//
// Upstream: `component/components/ComponentRadiantDaisy`. A cast walks a beam
// from half a block ahead of the caster at 1.5 above its feet, in steps of
// `look * 0.25`: the first living entity it meets in a 0.5 box is hurt for
// `12 + 3 * (potency + bounce)` and blinded for
// `40 + 20 * (potency + bounce)`, and an occluding block bounces the beam
// (each axis away from the wall) at a cost of 0.5 potency.

/// The beam's step length: `motion = look * 0.25`.
pub const RADIANT_STEP: f64 = 0.25;
/// The entity search's half-extent: `new AABB(pos - 0.25, pos + 0.25)`.
pub const RADIANT_BOX: f64 = 0.25;
/// What one bounce costs: `potencyMod -= 0.5`.
pub const RADIANT_BOUNCE_COST: f64 = 0.5;

/// `for (int i = 0; i < 200 + 100 * size; i++)`: the beam's step count. The
/// `size` the staff passes is [`spell_size`] (`SIZE_BASE + SIZE_PER_LEVEL * size`),
/// so a size-0 staff walks 500 steps (125 blocks).
#[must_use]
pub fn radiant_steps(size: i32) -> u32 {
    (200.0 + 100.0 * spell_size(size)) as u32
}

/// The beam's first position: the caster's feet plus `look * 0.5`, with the
/// jar's fixed `+1.5` above them (its `getY() + 1.5`, not the eye height).
#[must_use]
pub fn radiant_start(position: [f64; 3], look: [f64; 3]) -> [f64; 3] {
    [
        position[0] + look[0] * 0.5,
        position[1] + 1.5 + look[1] * 0.5,
        position[2] + look[2] * 0.5,
    ]
}

/// One step's displacement: `look * 0.25`.
#[must_use]
pub fn radiant_motion(look: [f64; 3]) -> [f64; 3] {
    [
        look[0] * RADIANT_STEP,
        look[1] * RADIANT_STEP,
        look[2] * RADIANT_STEP,
    ]
}

/// The box one beam position searches: `pos +/- 0.25`.
#[must_use]
pub fn radiant_box(center: [f64; 3]) -> ([f64; 3], [f64; 3]) {
    (
        [
            center[0] - RADIANT_BOX,
            center[1] - RADIANT_BOX,
            center[2] - RADIANT_BOX,
        ],
        [
            center[0] + RADIANT_BOX,
            center[1] + RADIANT_BOX,
            center[2] + RADIANT_BOX,
        ],
    )
}

/// `(float) (12 + 3.0 * (potency + potencyMod))`: the hit's damage. `bounce` is
/// the jar's `potencyMod`: 0 before any bounce, then -0.5 per bounce.
#[must_use]
pub fn radiant_damage(potency: i32, bounce: f64) -> f32 {
    (12.0 + 3.0 * (f64::from(potency) + bounce)) as f32
}

/// `40 + (int) (20.0 * (potency + potencyMod))`: the blindness's ticks.
#[must_use]
pub fn radiant_blindness(potency: i32, bounce: f64) -> i32 {
    40 + (20.0 * (f64::from(potency) + bounce)) as i32
}

/// The bounce penalty after one occluding block: the jar stops the beam when
/// `potency - potencyMod == -1.0` and otherwise takes
/// [`RADIANT_BOUNCE_COST`]. `None` is that stop. The stop cannot fire at the
/// reachable potency (0..=3) - `potency - potencyMod` only grows as the beam
/// bounces - so it is kept as the jar writes it and recorded in `notes.md`.
#[must_use]
pub fn radiant_bounce(potency: i32, bounce: f64) -> Option<f64> {
    if f64::from(potency) - bounce == -1.0 {
        None
    } else {
        Some(bounce - RADIANT_BOUNCE_COST)
    }
}

/// One axis of the bounce, as the jar's two sequential checks: a moving axis
/// whose forward neighbour is free reverses, then a moving axis whose backward
/// neighbour is free reverses again (an axis free on both sides ends where it
/// started).
#[must_use]
pub fn radiant_axis(motion: f64, forward_occludes: bool, backward_occludes: bool) -> f64 {
    let mut motion = motion;
    if !forward_occludes && motion < 0.0 {
        motion *= -1.0;
    }
    if !backward_occludes && motion > 0.0 {
        motion *= -1.0;
    }
    motion
}

#[cfg(test)]
mod staff_tests {
    use super::*;

    #[test]
    fn an_efficiency_level_divides_the_spells_cost() {
        // `ComponentBase.getManaCost() / (efficiency + 1)`, the staff's check.
        assert_eq!(mana_cost(8.0, 0), 8.0);
        assert_eq!(mana_cost(8.0, 1), 4.0);
        assert_eq!(mana_cost(36.0, 2), 12.0);
        assert_eq!(mana_cost(6.0, 3), 1.5);
    }

    #[test]
    fn a_cast_under_its_cost_is_refused_and_a_paid_one_is_spent() {
        // `ManaAttachment.getMana() >= cost`, then `setMana(mana - cost)`.
        assert_eq!(spend(40.0, 40.0, 8.0), Some(32.0));
        assert_eq!(spend(8.0, 40.0, 8.0), Some(0.0));
        assert_eq!(spend(7.9, 40.0, 8.0), None);
        // `setMana` clamps into `0..=max`.
        assert_eq!(spend(40.0, 40.0, 0.0), Some(40.0));
        assert_eq!(spend(2.0, 1.0, 1.0), Some(1.0));
    }

    #[test]
    fn mana_regenerates_one_every_five_ticks_up_to_the_maximum() {
        // The player tick: `tickCount % 5 == 0` then `setMana(mana + 1)`.
        assert!(regen_due(0) && regen_due(5) && regen_due(1000));
        assert!(!regen_due(1) && !regen_due(4) && !regen_due(999));
        assert_eq!(regen(31.0, 40.0), 32.0);
        assert_eq!(regen(40.0, 40.0), 40.0);
        assert_eq!(regen(39.5, 40.0), 40.0);
    }

    #[test]
    fn the_spell_box_is_the_cast_point_plus_or_minus_its_size() {
        // `caster + RANGE * look`, then `x-size .. x+size`
        // (`SIZE_BASE + SIZE_PER_LEVEL * size`).
        assert_eq!(
            cast_point([0.0, 64.0, 0.0], [0.0, 0.0, 1.0]),
            [0.0, 64.0, 3.0]
        );
        assert_eq!(
            cast_point([1.5, 65.0, -2.0], [1.0, 0.0, 0.0]),
            [4.5, 65.0, -2.0]
        );
        assert_eq!(spell_size(0), 3.0);
        assert_eq!(spell_size(2), 7.0);
        let (min, max) = spell_box([10.0, 64.0, 0.0], 3.0);
        assert_eq!(min, [7.0, 61.0, -3.0]);
        assert_eq!(max, [13.0, 67.0, 3.0]);
    }

    #[test]
    fn every_component_carries_its_jars_mana_cost() {
        // `new ComponentAllium()` -> `super(Blocks.ALLIUM, 8)`: one per
        // registered component that has a component recipe.
        assert_eq!(SPELL_COSTS.len(), 22);
        assert_eq!(spell_cost("rootsclassic:allium"), Some(8.0));
        assert_eq!(spell_cost("rootsclassic:apple"), Some(16.0));
        assert_eq!(spell_cost("rootsclassic:flare_orchid"), Some(36.0));
        assert_eq!(spell_cost("rootsclassic:red_tulip"), Some(6.0));
        assert_eq!(spell_cost("rootsclassic:none"), None);
    }

    #[test]
    fn the_apple_turns_each_bad_effect_into_its_good_one() {
        // `ComponentApple.doEffect`: the caster's effects are cleared, then
        // every bad one comes back as its good counterpart with the jar's
        // duration and its amplifier raised by the spell's potency.
        assert_eq!(
            apple_effect("minecraft:slowness", 0, 0),
            Some(("minecraft:speed", 0))
        );
        assert_eq!(
            apple_effect("minecraft:mining_fatigue", 1, 2),
            Some(("minecraft:haste", 3))
        );
        assert_eq!(
            apple_effect("minecraft:poison", 2, 1),
            Some(("minecraft:regeneration", 3))
        );
        assert_eq!(
            apple_effect("minecraft:wither", 0, 1),
            Some(("minecraft:regeneration", 1))
        );
        assert_eq!(
            apple_effect("minecraft:blindness", 0, 1),
            Some(("minecraft:night_vision", 1))
        );
        assert_eq!(
            apple_effect("minecraft:nausea", 0, 0),
            Some(("minecraft:night_vision", 0))
        );
        assert_eq!(
            apple_effect("minecraft:hunger", 0, 1),
            Some(("minecraft:saturation", 1))
        );
        assert_eq!(
            apple_effect("minecraft:weakness", 0, 1),
            Some(("minecraft:strength", 1))
        );
        // Eight rows, and no good effect is re-added: the jar cleared them.
        assert_eq!(APPLE_SWAPS.len(), 8);
        assert_eq!(apple_effect("minecraft:speed", 0, 3), None);
        assert_eq!(apple_effect("minecraft:regeneration", 0, 3), None);
        assert_eq!(apple_effect("minecraft:resistance", 0, 3), None);
    }

    #[test]
    fn the_nether_wart_spell_burns_and_scales_with_potency() {
        // `ComponentNetherWart.doEffect`: `(int) (5 + 3 * potency)` damage,
        // `igniteForSeconds((int) (4 + 3 * potency))`, and a player target is
        // skipped only when the common config's `disablePVP` is on.
        assert_eq!(spell_cost("rootsclassic:nether_wart"), Some(10.0));
        assert_eq!(nether_wart_damage(0), 5.0);
        assert_eq!(nether_wart_damage(1), 8.0, "the brief's 5 + 3");
        assert_eq!(nether_wart_damage(3), 14.0);
        assert_eq!(nether_wart_fire_seconds(0), 4);
        assert_eq!(nether_wart_fire_seconds(1), 7);
        assert_eq!(nether_wart_fire_seconds(2), 10);
        assert_eq!(
            nether_wart_fire_seconds(1) * 20,
            140,
            "seven seconds is the ~140 fire ticks"
        );
        assert!(pvp_targets(false, true), "mobs are always hit");
        assert!(pvp_targets(true, false), "players are hit by default");
        assert!(!pvp_targets(true, true), "disablePVP skips players");
        let default = Chances::default();
        assert!(!default.disable_pvp(), "the jar's default is false");
        assert!(Chances::from_toml("[magic]\ndisablePVP = true\n").disable_pvp());
        assert!(!Chances::from_toml("[magic]\ndisablePVP = false\n").disable_pvp());
    }

    #[test]
    fn the_dandelion_launches_targets_along_the_casters_look() {
        // `ComponentDandelion.doEffect`: the target's delta movement becomes
        // the caster's look vector on x/z, with the y replaced by
        // `potency == 0 ? 1.0 : 1.0 + 0.5 * potency` (the jar casts it to a
        // float; the look vector's own y is never kept).
        assert_eq!(dandelion_velocity([0.0, -0.3, 0.954], 0), [0.0, 1.0, 0.954]);
        assert_eq!(dandelion_velocity([0.0, -0.3, 0.954], 1), [0.0, 1.5, 0.954]);
        assert_eq!(dandelion_velocity([-0.6, 0.2, 0.8], 2), [-0.6, 2.0, 0.8]);
        assert_eq!(dandelion_velocity([0.5, -1.0, 0.0], 0), [0.5, 1.0, 0.0]);
        assert_eq!(spell_cost("rootsclassic:dandelion"), Some(8.0));
    }

    #[test]
    fn the_damage_spells_scale_with_potency() {
        // `(int) (5 + 2 * potency)` and the vulnerability left behind
        // (`1.0 + 0.5 * potency`); the rose's `9 + 2 * potency` and thorns.
        assert_eq!(allium_damage(0), 5.0);
        assert_eq!(allium_damage(3), 11.0);
        assert_eq!(allium_vulnerability(0), 1.0);
        assert_eq!(allium_vulnerability(2), 2.0);
        assert_eq!(rose_damage(1), 11.0);
        assert_eq!(rose_thorns(0), 2.0);
        assert_eq!(rose_thorns(4), 6.0);
    }

    #[test]
    fn a_staffs_uses_are_its_base_plus_efficiency_levels() {
        // `StaffItem.createData`: `staffUsesBasic + staffUsesEfficiency * efficiency`.
        assert_eq!(staff_uses(15, 15, 0), 15);
        assert_eq!(staff_uses(15, 15, 2), 45);
        assert_eq!(staff_uses(1, 0, 9), 1);
    }

    #[test]
    fn the_imbuer_takes_forty_one_ticks_and_needs_both_slots() {
        // `serverTick`: progress rises only with a rod *and* a powder, and it crafts above 40.
        let mut progress = 0;
        for tick in 1..=40 {
            let (next, crafted) = imbue(progress, true, true);
            assert_eq!(next, tick);
            assert!(!crafted);
            progress = next;
        }
        assert_eq!(imbue(40, true, true), (0, true));
        // A missing slot holds it where it is.
        assert_eq!(imbue(7, false, true), (7, false));
        assert_eq!(imbue(7, true, false), (7, false));
    }

    #[test]
    fn the_magic_config_keys_are_read_with_the_jars_defaults_and_ranges() {
        let default = Chances::default();
        assert_eq!(default.staff_uses_basic(), 15);
        assert_eq!(default.staff_uses_efficiency(), 15);
        let read = Chances::from_toml("[magic]\nstaffUsesBasic = 30\nstaffUsesEfficiency = 3\n");
        assert_eq!(read.staff_uses_basic(), 30);
        assert_eq!(read.staff_uses_efficiency(), 3);
        // Out of the jar's `1..=100` range: the default stays.
        let bad = Chances::from_toml("[magic]\nstaffUsesBasic = 0\nstaffUsesEfficiency = 101\n");
        assert_eq!(bad.staff_uses_basic(), 15);
        assert_eq!(bad.staff_uses_efficiency(), 15);
    }

    #[test]
    fn the_chorus_moves_the_caster_along_its_look() {
        // `ComponentChorus.doEffect`: a player caster is moved to
        // `pos + look * (8.0 + 8.0 * potency)` (the jar's `setPos`; the look is
        // the caster's own and its y is used, not replaced).
        assert_eq!(
            chorus_target([40.5, 120.0, 30.5], [0.0, 0.0, -1.0], 0),
            [40.5, 120.0, 22.5]
        );
        assert_eq!(
            chorus_target([40.5, 120.0, 30.5], [0.0, 0.0, -1.0], 1),
            [40.5, 120.0, 14.5]
        );
        // Potency 2 is 24 blocks; a vertical look moves y alone.
        assert_eq!(
            chorus_target([0.0, 64.0, 0.0], [0.0, 1.0, 0.0], 2),
            [0.0, 88.0, 0.0]
        );
        // The offset is the distance times the look as given, not a
        // normalized one: the jar never normalizes it.
        assert_eq!(
            chorus_target([1.0, 2.0, 3.0], [0.5, 0.0, 0.5], 0),
            [5.0, 2.0, 7.0]
        );
        assert_eq!(spell_cost("rootsclassic:chorus"), Some(12.0));
    }

    #[test]
    fn the_peony_heals_for_the_flowers_around_the_caster() {
        // `ComponentPeony.doEffect`: `heal(pos.size() / 2 + (potency * 2))`,
        // an integer division of the collection count (9 flowers heal 4, not 4.5).
        assert_eq!(peony_heal(10, 0), 5.0, "the brief's ten flowers");
        assert_eq!(peony_heal(11, 0), 5.0);
        assert_eq!(peony_heal(9, 0), 4.0);
        assert_eq!(peony_heal(0, 1), 2.0, "the brief's no flowers at potency 1");
        assert_eq!(peony_heal(3, 2), 5.0);
        assert_eq!(peony_heal(0, 0), 0.0);
        // `castingAction`'s scan: x/z `-5..5`, y `-1..2`, around the block position.
        assert_eq!(peony_box([40, 120, 30]), ([35, 119, 25], [44, 121, 34]));
        assert_eq!(peony_box([0, 0, 0]), ([-5, -1, -5], [4, 1, 4]));
        // FlowerBlock (the tag), TallFlowerBlock, DoublePlantBlock - and nothing else.
        assert!(peony_counts("minecraft:poppy", true));
        assert!(peony_counts("minecraft:peony", false));
        assert!(peony_counts("minecraft:tall_grass", false));
        assert!(!peony_counts("minecraft:stone", false));
        assert!(!peony_counts("rootsclassic:mortar", false));
        assert!(!peony_counts("minecraft:oak_log", false));
    }
}

#[cfg(test)]
mod lilac_tests {
    use super::*;

    #[test]
    fn the_lilac_reaches_and_grows_on_the_jars_rolls() {
        // `RootsUtil.getRayTrace(level, caster, 4 + 2 * (int) size)`: the ray
        // is `reach * 10` samples of 0.1, so the reach is in blocks.
        assert_eq!(lilac_reach(0), 4);
        assert_eq!(lilac_reach(1), 6);
        assert_eq!(lilac_reach(3), 10);
        // `random.nextInt(5 - potency)`.
        assert_eq!(lilac_bound(0), 5);
        assert_eq!(lilac_bound(1), 4);
        assert_eq!(lilac_bound(2), 3);
        assert_eq!(lilac_bound(3), 2);
        assert_eq!(lilac_bound(4), 1);
        // The jar throws above potency 4 (nextInt needs a positive bound); the
        // mortar caps potency at 3, and the port keeps the smallest legal bound.
        assert_eq!(lilac_bound(5), 1);
        assert_eq!(lilac_bound(9), 1);
        // `... < 2`: two of five rolls at potency 0, two of three at potency 2,
        // and every legal roll at potency 3 (the brief's guarantee).
        assert_eq!(
            (0..lilac_bound(0))
                .filter(|roll| lilac_grows(*roll))
                .count(),
            2
        );
        assert_eq!(
            (0..lilac_bound(2))
                .filter(|roll| lilac_grows(*roll))
                .count(),
            2
        );
        assert!((0..lilac_bound(3)).all(lilac_grows));
        assert!((0..lilac_bound(4)).all(lilac_grows));
        assert!(!lilac_grows(2) && !lilac_grows(4));
        assert_eq!(spell_cost("rootsclassic:lilac"), Some(14.0));
    }
}

#[cfg(test)]
mod sunflower_tests {
    use super::*;

    #[test]
    fn the_sunflower_hits_each_target_for_its_own_share() {
        // `ComponentSunflower.doEffect`: an undead target takes
        // `(int) (5 + 4 * potency)`, is ignited for that many seconds and gets
        // weakness + slowness (amplifier `2 + potency`, 15 ticks); every other
        // target takes `(int) (3 + 2 * potency)`.
        assert_eq!(sunflower_damage(0, true), 5.0);
        assert_eq!(sunflower_damage(1, true), 9.0);
        assert_eq!(sunflower_damage(3, true), 17.0);
        assert_eq!(sunflower_damage(0, false), 3.0);
        assert_eq!(sunflower_damage(1, false), 5.0);
        assert_eq!(sunflower_damage(3, false), 9.0);
        assert_eq!(sunflower_fire_seconds(0), 5);
        assert_eq!(sunflower_fire_seconds(1), 9);
        assert_eq!(sunflower_fire_seconds(0) * 20, 100, "five seconds");
        assert_eq!(sunflower_amplifier(0), 2);
        assert_eq!(sunflower_amplifier(2), 4);
        assert_eq!(SUNFLOWER_POTION_DURATION, 15);
        // The jar's running total, for the record: it adds each share and deals
        // the sum to the next target too, so a zombie then two cows take 5, 8
        // and 11.
        let mut total = 0.0;
        let jar: Vec<f32> = [true, false, false]
            .iter()
            .map(|&undead| {
                total += if undead { 5.0 } else { 3.0 };
                total
            })
            .collect();
        assert_eq!(jar, [5.0, 8.0, 11.0]);
        // The fixed rule gives each target its own share: the second cow takes
        // 3, not 8 (the slice's in-game assertion).
        let fixed: Vec<f32> = [true, false, false]
            .iter()
            .map(|&undead| sunflower_damage(0, undead))
            .collect();
        assert_eq!(fixed, [5.0, 3.0, 3.0]);
        assert_eq!(spell_cost("rootsclassic:sunflower"), Some(16.0));
    }
}

#[cfg(test)]
mod azure_bluet_tests {
    use super::*;

    #[test]
    fn the_azure_bluet_tier_decides_what_it_breaks() {
        // `ComponentAzureBluet.destroyBlockSafe`: `tier = 2 + potency`;
        // `tier == 3` is diamond, above it netherite, otherwise iron.
        assert_eq!(azure_tier(0), AzureTier::Iron);
        assert_eq!(azure_tier(1), AzureTier::Diamond);
        assert_eq!(azure_tier(2), AzureTier::Netherite);
        assert_eq!(azure_tier(3), AzureTier::Netherite);
        // `Tier.getIncorrectBlocksForDrops()`: the vanilla block tag of each tier.
        assert_eq!(
            AzureTier::Iron.incorrect_tag(),
            "minecraft:incorrect_for_iron_tool"
        );
        assert_eq!(
            AzureTier::Diamond.incorrect_tag(),
            "minecraft:incorrect_for_diamond_tool"
        );
        assert_eq!(
            AzureTier::Netherite.incorrect_tag(),
            "minecraft:incorrect_for_netherite_tool"
        );
        // `!state.is(incorrect) && state.getDestroySpeed(...) != -1`: obsidian
        // (50) goes once the tier can drop it, a block of speed -1 (bedrock)
        // never does, and an unreadable speed never destroys.
        assert!(azure_destroys(false, Some(50.0)));
        assert!(!azure_destroys(true, Some(50.0)));
        assert!(!azure_destroys(false, Some(-1.0)));
        assert!(!azure_destroys(false, None));
        // The ray's reach, `4 + 2 * size` (the same `RootsUtil.getRayTrace`).
        assert_eq!(azure_reach(0), 4);
        assert_eq!(azure_reach(1), 6);
        assert_eq!(azure_reach(3), 10);
        // The six neighbours in the jar's order: above, below, east, west,
        // north, south.
        assert_eq!(
            AZURE_NEIGHBOURS,
            [
                [0, 1, 0],
                [0, -1, 0],
                [1, 0, 0],
                [-1, 0, 0],
                [0, 0, -1],
                [0, 0, 1]
            ]
        );
        assert_eq!(spell_cost("rootsclassic:azure_bluet"), Some(6.0));
    }
}

#[cfg(test)]
mod white_tulip_tests {
    use super::*;

    #[test]
    fn the_white_tulip_hurts_and_slows_with_potency() {
        // `ComponentWhiteTulip.doEffect`: `hurt(spellAttack(caster),
        // (int) (5 + 3 * potency))` and `new MobEffectInstance(MOVEMENT_SLOWDOWN,
        // 200 + 100 * potency, potency)` for every living target but the caster.
        assert_eq!(white_tulip_damage(0), 5.0);
        assert_eq!(white_tulip_damage(1), 8.0);
        assert_eq!(white_tulip_damage(2), 11.0);
        assert_eq!(white_tulip_slowness_ticks(0), 200);
        assert_eq!(white_tulip_slowness_ticks(1), 300);
        assert_eq!(white_tulip_slowness_ticks(2), 400);
        // `ComponentWhiteTulip`'s `super(Blocks.WHITE_TULIP, 10)`.
        assert_eq!(spell_cost("rootsclassic:white_tulip"), Some(10.0));
    }
}

#[cfg(test)]
mod blue_orchid_tests {
    use super::*;

    #[test]
    fn the_blue_orchid_turns_soil_to_dirt_and_lifts_what_it_covers() {
        // `ComponentBlueOrchid.doEffect` touches only these soil families: the
        // three vanilla tags, grass (also in the dirt tag) and gravel.
        assert!(blue_orchid_soil(
            "minecraft:grass_block",
            false,
            false,
            false
        ));
        assert!(blue_orchid_soil("minecraft:gravel", false, false, false));
        assert!(blue_orchid_soil("minecraft:stone", true, false, false));
        assert!(blue_orchid_soil("minecraft:dirt", false, true, false));
        assert!(blue_orchid_soil("minecraft:sand", false, false, true));
        assert!(!blue_orchid_soil("minecraft:obsidian", false, false, false));
        // `setDeltaMovement(x, 0.65 + nextDouble() + 0.25 * potency, z)`.
        assert_eq!(blue_orchid_lift(0, 0.0), 0.65);
        assert_eq!(blue_orchid_lift(1, 0.0) - blue_orchid_lift(0, 0.0), 0.25);
        assert_eq!(blue_orchid_lift(2, 0.5) - blue_orchid_lift(0, 0.5), 0.5);
        // `4 + 2 * size`, the same stepped ray as the lilac's.
        assert_eq!(blue_orchid_reach(0), 4);
        assert_eq!(blue_orchid_reach(3), 10);
        // The decoration's draws in the jar's order: four 1-in-3 corners, four
        // always-drawn cardinals (`nextInt(1)`), the centre (no draw), four more
        // 1-in-3 corners and the top (no draw).
        let thirds = BLUE_ORCHID_DECOR
            .iter()
            .filter(|(_, den)| *den == Some(3))
            .count();
        let ones = BLUE_ORCHID_DECOR
            .iter()
            .filter(|(_, den)| *den == Some(1))
            .count();
        let always = BLUE_ORCHID_DECOR
            .iter()
            .filter(|(_, den)| den.is_none())
            .count();
        assert_eq!(
            (BLUE_ORCHID_DECOR.len(), thirds, ones, always),
            (14, 8, 4, 2)
        );
        assert_eq!(BLUE_ORCHID_DECOR[8], ([0, 2, 0], None));
        assert_eq!(BLUE_ORCHID_DECOR[13], ([0, 3, 0], None));
        // `ComponentBlueOrchid`'s `super(Blocks.BLUE_ORCHID, 14)`.
        assert_eq!(spell_cost("rootsclassic:blue_orchid"), Some(14.0));
    }
}

#[cfg(test)]
mod pink_tulip_tests {
    use super::*;

    #[test]
    fn the_pink_tulip_hurts_each_target_and_heals_its_caster_once() {
        // `ComponentPinkTulip.doEffect`: every living target in the spell box
        // but the caster takes `(int) (3 + 2 * potency)`, and the caster is
        // healed `targets.size() * (1.0 + 0.5 * potency)`.
        assert_eq!(pink_tulip_damage(0), 3.0);
        assert_eq!(pink_tulip_damage(1), 5.0);
        assert_eq!(pink_tulip_damage(2), 7.0);
        assert_eq!(pink_tulip_damage(3), 9.0);
        // The brief's two targets at potency 0: one heal of 2 (14 -> 16).
        assert_eq!(pink_tulip_heal(2, 0), 2.0);
        assert_eq!(pink_tulip_heal(2, 1), 3.0);
        assert_eq!(pink_tulip_heal(1, 0), 1.0);
        assert_eq!(pink_tulip_heal(0, 2), 0.0);
        // The jar heals inside the loop: two targets heal twice (14 -> 18).
        assert_eq!(pink_tulip_heal(2, 0) * 2.0, 4.0);
        // `ComponentPinkTulip`'s `super(Blocks.PINK_TULIP, 10)`.
        assert_eq!(spell_cost("rootsclassic:pink_tulip"), Some(10.0));
    }
}

#[cfg(test)]
mod lily_pad_tests {
    use super::*;

    #[test]
    fn the_lily_pad_waters_the_five_blocks_around_its_aim() {
        // `ComponentLilyPad.doEffect`: `RootsUtil.getRayTrace(level, caster,
        // 4 + 2 * (int) size)`, the same stepped ray the lilac, the azure
        // bluet and the blue orchid ask.
        assert_eq!(lily_pad_reach(0), 4);
        assert_eq!(lily_pad_reach(1), 6);
        assert_eq!(lily_pad_reach(3), 10);
        // `pos.above()` then its west/east/north/south neighbours, in the
        // jar's order - never the block below.
        assert_eq!(
            LILY_PAD_OFFSETS,
            [[0, 1, 0], [-1, 1, 0], [1, 1, 0], [0, 1, -1], [0, 1, 1]]
        );
        assert!(
            LILY_PAD_OFFSETS.iter().all(|offset| offset[1] == 1),
            "every write is on the layer above the aim"
        );
        assert!(!LILY_PAD_OFFSETS.contains(&[0, -1, 0]));
        // `Blocks.WATER.defaultBlockState().setValue(LiquidBlock.LEVEL, 15)`.
        assert_eq!(LILY_PAD_WATER, "minecraft:water[level=15]");
        // `canBeReplaced(Fluids.WATER)` as the host answers it: only a
        // definite yes writes; an unavailable read never does.
        assert!(lily_pad_replaces(Some(true)));
        assert!(!lily_pad_replaces(Some(false)));
        assert!(!lily_pad_replaces(None));
        // `ComponentLilyPad`'s `super(Blocks.LILY_PAD, 8)`.
        assert_eq!(spell_cost("rootsclassic:lily_pad"), Some(8.0));
    }
}

#[cfg(test)]
mod radiant_daisy_tests {
    use super::*;

    #[test]
    fn the_radiant_daisy_beam_steps_bounces_and_blinds() {
        // `for (int i = 0; i < 200 + 100 * size; i++)`, where the staff passes
        // `SIZE_BASE + SIZE_PER_LEVEL * size` (3.0 at a size-0 staff): 500
        // steps of 0.25 - 125 blocks of travel.
        assert_eq!(radiant_steps(0), 500);
        assert_eq!(radiant_steps(1), 700);
        assert_eq!(radiant_steps(2), 900);
        // The first position is half a block along the look, at the jar's
        // fixed 1.5 above the caster's feet (its `getY() + 1.5`, not the eye
        // height).
        assert_eq!(
            radiant_start([10.0, 64.0, -2.0], [0.0, 0.0, 1.0]),
            [10.0, 65.5, -1.5]
        );
        assert_eq!(
            radiant_start([0.0, 0.0, 0.0], [0.0, -1.0, 0.0]),
            [0.0, 1.0, 0.0]
        );
        // Each step is a quarter of the look; the search box is 0.5 wide.
        assert_eq!(radiant_motion([0.0, 0.0, 1.0]), [0.0, 0.0, 0.25]);
        assert_eq!(radiant_motion([0.6, 0.0, 0.8]), [0.15, 0.0, 0.2]);
        assert_eq!(
            radiant_box([1.0, 2.0, 3.0]),
            ([0.75, 1.75, 2.75], [1.25, 2.25, 3.25])
        );
        // `(float) (12 + 3.0 * (potency + potencyMod))` and
        // `40 + (int) (20.0 * (potency + potencyMod))`.
        assert_eq!(radiant_damage(0, 0.0), 12.0);
        assert_eq!(radiant_damage(1, 0.0), 15.0);
        assert_eq!(radiant_damage(0, -0.5), 10.5);
        assert_eq!(radiant_damage(1, -1.0), 12.0);
        assert_eq!(radiant_blindness(0, 0.0), 40);
        assert_eq!(radiant_blindness(1, 0.0), 60);
        assert_eq!(radiant_blindness(0, -0.5), 30);
        assert_eq!(radiant_blindness(0, -2.0), 0);
        // One occluding block costs half a potency. The jar's stop branch
        // (`potency - potencyMod == -1.0`) cannot fire at potency 0..=3:
        // `potency - potencyMod` only grows as the beam bounces.
        assert_eq!(radiant_bounce(0, 0.0), Some(-0.5));
        assert_eq!(radiant_bounce(0, -0.5), Some(-1.0));
        assert_eq!(radiant_bounce(3, -1.0), Some(-1.5));
        assert_eq!(radiant_bounce(-1, 0.0), None);
        // Each axis reverses only away from an occluding block, and the jar's
        // two checks run in sequence: an axis with both sides free flips twice
        // and ends where it started.
        assert_eq!(radiant_axis(-1.0, false, true), 1.0);
        assert_eq!(radiant_axis(1.0, true, false), -1.0);
        assert_eq!(radiant_axis(-1.0, true, false), -1.0);
        assert_eq!(radiant_axis(1.0, false, true), 1.0);
        assert_eq!(radiant_axis(-1.0, false, false), -1.0);
        assert_eq!(radiant_axis(0.0, false, false), 0.0);
        // `ComponentRadiantDaisy`'s `super(RootsRegistry.RADIANT_DAISY, 24)`.
        assert_eq!(spell_cost("rootsclassic:radiant_daisy"), Some(24.0));
    }
}

/// `4 + 2 * (int) size`, the poisonous potato's stepped ray length in blocks,
/// where `size` is the cast's `SIZE_BASE + SIZE_PER_LEVEL * level` (the jar's
/// `(int)` truncates it): 10 blocks at a size-0 staff, then 4 more per level.
#[must_use]
pub fn poisonous_potato_reach(size: i32) -> u32 {
    u32::try_from(4 + 2 * (spell_size(size) as i32)).unwrap_or(1)
}

#[cfg(test)]
mod poisonous_potato_tests {
    use super::*;

    #[test]
    fn the_poisonous_potato_ray_reaches_the_jars_distance() {
        // `ComponentPoisonousPotato.doEffect`: `RootsUtil.getRayTrace(level,
        // caster, 4 + 2 * (int) size)`, where the staff passes
        // `SIZE_BASE + SIZE_PER_LEVEL * size` (3.0 at a size-0 staff).
        assert_eq!(poisonous_potato_reach(0), 10);
        assert_eq!(poisonous_potato_reach(1), 14);
        assert_eq!(poisonous_potato_reach(2), 18);
        // The jar's `(int) size` truncates the staff's double.
        assert_eq!(
            poisonous_potato_reach(0),
            u32::try_from(4 + 2 * (spell_size(0) as i32)).unwrap()
        );
        // `ComponentPoisonousPotato`'s `super(Items.POISONOUS_POTATO, 24)`.
        assert_eq!(spell_cost("rootsclassic:poisonous_potato"), Some(24.0));
    }
}

/// The living tools' item ids (`RootsRegistry`'s five `living_*` items, in its
/// registration order).
pub const LIVING_TOOLS: [&str; 5] = [
    "rootsclassic:living_sword",
    "rootsclassic:living_shovel",
    "rootsclassic:living_pickaxe",
    "rootsclassic:living_axe",
    "rootsclassic:living_hoe",
];

/// The living tier's durability (`RootsItemTier.LIVING`'s
/// `SimpleTier(…, 192, 6.0f, 2.0f, 18, …)`).
pub const LIVING_DURABILITY: u32 = 192;

/// `RootsUtil.randomlyRepair`'s draw: `rnd.nextInt(80) == 0`.
pub const LIVING_REPAIR_ODDS: i32 = 80;

/// `RootsUtil.randomlyRepair`'s effect: a damaged stack loses one point of
/// damage on a zero draw; an undamaged one (or any other draw) changes nothing.
#[must_use]
pub fn living_repair(damage: u32, roll: i32) -> Option<u32> {
    if damage == 0 || roll != 0 {
        return None;
    }
    Some(damage - 1)
}

#[cfg(test)]
mod living_tool_tests {
    use super::*;

    #[test]
    fn a_living_tool_repairs_one_point_at_the_jars_odds() {
        // `RootsUtil.randomlyRepair`: `stack.isDamaged() && rnd.nextInt(80) == 0`
        // then `setDamageValue(getDamageValue() - 1)`.
        assert_eq!(living_repair(5, 0), Some(4));
        assert_eq!(living_repair(1, 0), Some(0));
        assert_eq!(living_repair(5, 1), None);
        assert_eq!(living_repair(5, LIVING_REPAIR_ODDS - 1), None);
        // An undamaged stack stays undamaged even on a zero draw.
        assert_eq!(living_repair(0, 0), None);
        // `RootsItemTier.LIVING`'s `SimpleTier(…, 192, 6.0f, 2.0f, 18, …)`.
        assert_eq!(LIVING_DURABILITY, 192);
        // The jar's five living items, all in this mod's own namespace.
        assert_eq!(LIVING_TOOLS.len(), 5);
        for id in LIVING_TOOLS {
            assert!(id.starts_with("rootsclassic:living_"), "{id}");
        }
    }
}
