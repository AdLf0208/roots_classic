//! Roots Classic for Horizon — the one `impl Hooks` at the crate root.
//!
//! Slice 1 of the content half: the three herbs and the loop they feed.
//!
//! - `register_configs` + `config_loading`: `config/rootsclassic-common.toml`, the jar's own
//!   `[items]` chances, written with its defaults when the file is missing.
//! - `loot_drops`: the jar's global loot modifier. A broken `short_grass`, a fully grown crop, a
//!   ripe `nether_wart`, a `chorus_flower` or leaves that dropped no leaf block may add its herb.
//! - `consume_effect`: the mod's own `rootsclassic:heal` kind, the heal `RootsFoodItem` applies.
//!
//! Slice 2 adds the powder chain that makes the herbs survival-obtainable:
//!
//! - `Powder` (an [`ItemPart`] on `rootsclassic:mutating_powder`): the jar's `MutatingPowderItem`.
//!   A four-block stepped ray names a block, the 5×5×5 box around it is scanned for item entities,
//!   and when the box's stacks are exactly one mutation's inputs the block becomes the herb, the
//!   entities are discarded and the recipe's side effect runs.
//! - `GrowthPowder` (on `rootsclassic:growth_powder`): the jar's `GrowthPowderItem`. Dirt becomes
//!   grass, water with air above grows a lily pad, and anything else gets one bone-meal growth.
//!
//! The pure rules live in [`runtime`], copied byte for byte from the retired `.hnmod` for slice 1;
//! this file is the glue only. The carried content (`assets/`, `data/`) is in this same package, so
//! the herbs, items and recipes arrive with the code instead of a second download.
pub mod runtime;

use std::sync::Mutex;
use std::sync::OnceLock;

use mod_api::{
    self, ActiveEffect, AttachmentCodec, AttachmentError, AttachmentType, BlockClick,
    BlockEntityEvent, BlockEntityPart, BlockEntityRef, BlockEntityTickEvent, BlockEntityTickReply,
    BlockEntityTicksEvent, BlockPart, BlockUpdateFlags, ComponentId, Compound, Config, ConfigKind,
    ConfigLoadingEvent, ConsumeEffectEvent, EffectKey, Hand, Hooks, Host, HostBlockStates,
    HostSide, HostTransaction, Identifier, InteractionResult, InventoryTickEvent, ItemKey,
    ItemPart, ItemPlace, ItemResource, ItemStack, LevelRef, LevelSide, LootDropsEvent,
    ModContainer, PlayerRef, PlayerTickPostEvent, RandomSource, RegisterConfigsEvent, Registrar,
    RegistrationContext, ReleaseUsingEvent, ServerHost, SoundSource, Tag, Text, UseDurationEvent,
    UseItemEvent, UseItemOnEvent, UseOnEvent, UseWithoutItemEvent,
};

/// This mod's id, which the manifest and the config file both use.
const MOD_ID: &str = "rootsclassic";

/// The consume effect kind the jar's food items carry (`registry/RootsFoods`).
const HEAL: &str = "rootsclassic:heal";

/// The jar's global loot condition: a shears never forages.
const SHEARS: &str = "minecraft:shears";

/// `MutatingPowderItem`'s item, and its recipe's prerequisite.
const MUTATING_POWDER: &str = "rootsclassic:mutating_powder";
/// `GrowthPowderItem`'s item.
const GROWTH_POWDER: &str = "rootsclassic:growth_powder";
/// `DruidKnifeItem`'s item.
const BARK_KNIFE: &str = "rootsclassic:bark_knife";
/// The mortar block: the eight-slot station the component recipes are made in.
const MORTAR: &str = "rootsclassic:mortar";
/// The block entity type's path, in this mod's namespace.
const MORTAR_TYPE: &str = "mortar";
/// The item the pestle produces.
const SPELL_POWDER: &str = "rootsclassic:spell_powder";
/// The tool that activates a component recipe; never an ingredient.
const PESTLE: &str = "rootsclassic:pestle";

/// The axe-strip sound the knife plays when it strips a log.
const AXE_STRIP: &str = "minecraft:item.axe.strip";

/// The NeoForge persistent-data key the midnight bloom writes (`Const.NBT_SKIP_TICKS`).
const SKIP_TICKS: &str = "rootsclassic:RMOD_skipTicks";

/// The blindness a radiant daisy puts on the player: 1200 ticks, amplifier 0.
const BLINDNESS_TICKS: i32 = 1200;

/// The fire a flare orchid puts on the player: `igniteForSeconds(20)`.
const FLARE_FIRE_TICKS: i32 = 20 * 20;

/// How long a rain ritual's weather lasts. The jar only flips the level-data
/// flag (`setRaining`) and leaves the level's own timer, which can be zero and
/// flip it straight back; the port gives the new weather a fresh 6000-tick
/// timer (a recorded deviation, `notes.md`).
const RAIN_TICKS: i32 = 6000;

/// The two powder items and the effect they apply, resolved once at registration.
struct PowderIds {
    mutating: ItemKey,
    growth: ItemKey,
    blindness: EffectKey,
}

static POWDER: OnceLock<PowderIds> = OnceLock::new();

/// The bark items the knife drops, resolved once at registration, in
/// [`runtime::BARKS`] order so a peeling's id finds its key by position.
struct KnifeIds {
    barks: [ItemKey; runtime::BARKS.len()],
}

static KNIFE: OnceLock<KnifeIds> = OnceLock::new();

/// The keys the mortar's glue names, resolved once at registration.
struct MortarIds {
    powder: ItemKey,
}

static MORTAR_IDS: OnceLock<MortarIds> = OnceLock::new();

/// The item keys the runtime's rules name, resolved once at registration.
///
/// The runtime names items by id (`rootsclassic:old_root`); the API identifies them by `ItemKey`.
/// Every one of these is declared by this package's own `data/`, and a requested key is validated
/// after all declarations, so a missing item refuses the mod instead of failing silently.
struct Ids {
    old_root: ItemKey,
    verdant_sprig: ItemKey,
    infernal_bulb: ItemKey,
    dragons_eye: ItemKey,
    berries: [ItemKey; runtime::BERRIES.len()],
    shears: ItemKey,
}

static IDS: OnceLock<Ids> = OnceLock::new();

/// The `[items]` chances the game loaded. `ConfigKind::Common` loads once per process, before any
/// world, exactly as NeoForge loads the jar's common config; the lock also carries a reload.
static CHANCES: Mutex<Option<runtime::Chances>> = Mutex::new(None);

#[derive(Default)]
struct Mod;

#[mod_api::horizon_mod]
impl Hooks for Mod {
    /// Resolve the keys the rules compare. The herbs the forage table rolls are this package's
    /// own items, so the requests are satisfied by the content beside the code.
    fn register(&self, r: &mut dyn Registrar, cx: &RegistrationContext) {
        let ids = Ids {
            old_root: r.item_key(runtime::OLD_ROOT),
            verdant_sprig: r.item_key(runtime::VERDANT_SPRIG),
            infernal_bulb: r.item_key(runtime::INFERNAL_BULB),
            dragons_eye: r.item_key(runtime::DRAGONS_EYE),
            berries: runtime::BERRIES.map(|berry| r.item_key(berry)),
            shears: r.item_key(SHEARS),
        };
        let _ = IDS.set(ids);
        // Slice 2: the two powders are Parts of their own items, so the game calls them only for
        // those stacks and the port never has to ask which item was used.
        let powder = PowderIds {
            mutating: r.item_key(MUTATING_POWDER),
            growth: r.item_key(GROWTH_POWDER),
            blindness: r.effect_key("minecraft:blindness"),
        };
        r.item_part(powder.mutating, Powder);
        r.item_part(powder.growth, GrowthPowder);
        let _ = POWDER.set(powder);
        // Slice 3: the bark knife is a Part of its own item, and the six barks
        // its maps name are this package's own items.
        let knife = KnifeIds {
            barks: runtime::BARKS.map(|bark| r.item_key(bark)),
        };
        let knife_key = r.item_key(BARK_KNIFE);
        r.item_part(knife_key, BarkKnife);
        let _ = KNIFE.set(knife);
        // Slice 4: the mortar is a block entity with eight one-item slots, no
        // menu (upstream has none) and no automation face; its clicks are a
        // Block Part and its slots are the declared container.
        let mortar = r.block_key(MORTAR);
        r.block_container(
            &mortar,
            ModContainer {
                slots: runtime::MORTAR_SLOTS,
                faces: std::array::from_fn(|_| Vec::new()),
                inputs: Vec::new(),
                outputs: Vec::new(),
                menu: None,
                // No facing property on these blocks, and no automation faces.
                facing: None,
            },
        );
        r.block_part(mortar, MortarClick);
        let kind = r.block_entity_type(MORTAR_TYPE).blocks(&[MORTAR]).build();
        if let Err(error) = r.block_entity_part(&kind, MortarEntity) {
            cx.refuse(&error.to_string());
        }
        let _ = MORTAR_IDS.set(MortarIds {
            powder: r.item_key(SPELL_POWDER),
        });
        // Slice 5: the altar, the braziers and the ten standing stones.
        let altar = r.block_key(ALTAR);
        r.block_container(
            &altar,
            ModContainer {
                slots: ALTAR_SLOTS,
                faces: std::array::from_fn(|_| Vec::new()),
                inputs: Vec::new(),
                outputs: Vec::new(),
                menu: None,
                // No facing property on these blocks, and no automation faces.
                facing: None,
            },
        );
        r.block_part(altar, AltarClick);
        let kind = r.block_entity_type(ALTAR_TYPE).blocks(&[ALTAR]).build();
        if let Err(error) = r.block_entity_part(&kind, AltarEntity) {
            cx.refuse(&error.to_string());
        }
        let brazier = r.block_key(BRAZIER);
        r.block_container(
            &brazier,
            ModContainer {
                slots: 1,
                faces: std::array::from_fn(|_| Vec::new()),
                inputs: Vec::new(),
                outputs: Vec::new(),
                menu: None,
                // No facing property on these blocks, and no automation faces.
                facing: None,
            },
        );
        r.block_part(brazier, BrazierClick);
        let kind = r.block_entity_type(BRAZIER_TYPE).blocks(&[BRAZIER]).build();
        if let Err(error) = r.block_entity_part(&kind, BrazierEntity) {
            cx.refuse(&error.to_string());
        }
        let _ = STONE_EFFECTS.set(StoneEffects {
            speed: r.effect_key("minecraft:speed"),
            slowness: r.effect_key("minecraft:slowness"),
            regeneration: r.effect_key("minecraft:regeneration"),
        });
        for (name, path, stone) in STONES {
            let key = r.block_key(name);
            if stone == Some(StoneKind::Aesthetic) {
                r.block_part(key, AestheticClick);
            }
            if let Some(stone) = stone {
                let kind = r.block_entity_type(path).blocks(&[name]).build();
                if let Err(error) = r.block_entity_part(&kind, StoneEntity(stone)) {
                    cx.refuse(&error.to_string());
                }
            }
        }
        // Slice 12: the staff casts from its own item, and the Imbuer is a
        // two-slot block entity that turns a rod and a powder into one.
        let staff = r.item_key(STAFF);
        r.item_part(staff, Staff);
        let imbuer = r.block_key(IMBUER);
        r.block_container(
            &imbuer,
            ModContainer {
                slots: runtime::IMBUER_SLOTS,
                faces: std::array::from_fn(|_| Vec::new()),
                inputs: Vec::new(),
                outputs: Vec::new(),
                menu: None,
                // No facing property on these blocks, and no automation faces.
                facing: None,
            },
        );
        r.block_part(imbuer, ImbuerClick);
        let kind = r.block_entity_type(IMBUER_TYPE).blocks(&[IMBUER]).build();
        if let Err(error) = r.block_entity_part(&kind, ImbuerEntity) {
            cx.refuse(&error.to_string());
        }
        let _ = STAFF_IDS.set(StaffIds {
            staff,
            powder: r.item_key(SPELL_POWDER),
        });
        // Slice 26: the five living tools share one ItemPart, the self-repair.
        for id in runtime::LIVING_TOOLS {
            let key = r.item_key(id);
            r.item_part(key, LivingTool);
        }
    }

    /// Register `config/rootsclassic-common.toml` — the jar's own file name — as this mod's
    /// common config. The game writes `default` there when the file is missing, as NeoForge's
    /// `ModContainer.registerConfig` does, so a first run leaves the jar's defaults on disk.
    fn register_configs(&self, _host: HostSide, event: &mut RegisterConfigsEvent<'_>) {
        let default = default_config(runtime::Chances::default());
        event
            .configs
            .push(Config::new(MOD_ID, ConfigKind::Common, &default).file(runtime::CONFIG_FILE));
    }

    /// The game read a config; ours it is `rootsclassic`, so parse its `[items]` section. Every
    /// mod hears every config, so the id is checked.
    fn config_loading(&self, _host: HostSide, event: &mut ConfigLoadingEvent<'_>) {
        if event.config.mod_id == MOD_ID {
            loaded(&event.config.text);
        }
    }

    /// A block broke or a mob died and `event.drops` are what it rolled. Only a block has a forage
    /// table in this mod, so a death returns at once. The jar's `DropModifier.BlockDropModifier`:
    /// a broken `short_grass`, a crop at its last age, a ripe `nether_wart`, a `chorus_flower`, or
    /// leaves that dropped no leaf block, add one herb at their `1/N` config chance.
    fn loot_drops(&self, host: &mut dyn ServerHost, event: &mut LootDropsEvent<'_>) {
        let Some(ids) = IDS.get() else {
            return;
        };
        let context = event.context;
        let Some((_pos, state)) = context.block else {
            return;
        };
        // A shears is the jar's global condition: shearing a leaf must not also forage one.
        if context.tool.is_some_and(|tool| tool.item() == ids.shears) {
            return;
        }
        // `minecraft:wheat[age=7]` in one read: the block's id and its own `age` property.
        let Some(text) = host.block_state_string(state) else {
            return;
        };
        let (name, age) = split_state(&text);
        // The other half of the leaves rule: a block that already dropped itself (shears, silk
        // touch) forages nothing. `Block.asItem` is the block's own item, so this stays general.
        let dropped_itself = host
            .block_item(state.block())
            .is_some_and(|item| event.drops.iter().any(|stack| stack.item() == item));
        let Some(forage) = runtime::classify(name, age, dropped_itself) else {
            return;
        };
        let chance = runtime::chance(chances(), forage);
        if chance == 0 {
            return;
        }
        let Some(level) = host.level(context.dimension) else {
            return;
        };
        // `random.nextInt(chance) == 0`, drawn from the level's own stream in vanilla's order.
        let bound = i32::try_from(chance).unwrap_or(i32::MAX);
        let Some(Ok(draw)) = level.with_random(host, |random| random.next_int_bound(bound)) else {
            return;
        };
        if !runtime::rolls(chance, u32::try_from(draw).unwrap_or(0)) {
            return;
        }
        let item = match forage {
            runtime::Forage::OldRoot => ids.old_root,
            runtime::Forage::VerdantSprig => ids.verdant_sprig,
            runtime::Forage::InfernalBulb => ids.infernal_bulb,
            runtime::Forage::DragonsEye => ids.dragons_eye,
            runtime::Forage::Berry => {
                // `getRandomElement`: one uniform draw over the tag's five entries.
                let len = i32::try_from(runtime::BERRIES.len()).unwrap_or(1);
                let pick = level
                    .with_random(host, |random| random.next_int_bound(len))
                    .and_then(Result::ok)
                    .unwrap_or(0);
                let pick = usize::try_from(pick).unwrap_or(0);
                ids.berries.get(pick).copied().unwrap_or(ids.berries[0])
            }
        };
        if let Some(stack) = ItemStack::new(item, 1) {
            event.drops.push(stack);
        }
    }

    /// A consumable's effect of a mod's own kind: `rootsclassic:heal` carries the jar's
    /// `RootsFoodItem` heal amount, which no vanilla consume effect states exactly.
    fn consume_effect(&self, host: &mut dyn ServerHost, event: &mut ConsumeEffectEvent<'_>) {
        if event.kind != HEAL {
            return;
        }
        let Some(player) = host.players().acting_player() else {
            return;
        };
        let Some(living) = host.living(player.entity()) else {
            return;
        };
        let Some(current) = living.health(&*host) else {
            return;
        };
        let target = runtime::heal_target(current, heal_amount(event.data));
        if target <= current {
            return;
        }
        // `LivingEntity.heal`'s net effect: the game caps the result at the player's maximum.
        let _ = living.set_health(host, target);
    }

    /// `ComponentSpellsEvent.onLivingTick`: one mana every five ticks, up to the
    /// maximum. The level's game time has the same five-tick phase as the jar's
    /// `entity.tickCount` (a player's own tick count is not readable at this pin).
    fn player_tick_post(&self, host: HostSide<'_>, event: &mut PlayerTickPostEvent) {
        let HostSide::Server(host) = host else {
            return;
        };
        let player = event.player;
        let Some(level) = player.level(&*host) else {
            return;
        };
        let Some(time) = level.game_time(&*host) else {
            return;
        };
        if !runtime::regen_due(time) {
            return;
        }
        let Some(mut mana) = mana_of(host, player) else {
            return;
        };
        let next = runtime::regen(mana.mana, mana.max);
        if next == mana.mana {
            return;
        }
        mana.mana = next;
        set_mana(host, player, mana);
    }
}
/// The mutating powder's `ItemPart`: the jar's `MutatingPowderItem`. The game calls it only for
/// `rootsclassic:mutating_powder`, so the glue never asks which item was used.
struct Powder;

#[mod_api::horizon_part]
impl ItemPart for Powder {
    /// `Item.use`: ray-cast four blocks, scan the 5×5×5 box, and mutate the flower when the box
    /// holds exactly one recipe's inputs. Upstream answers `SUCCESS` on both sides, so the arm
    /// swings even when nothing matched; the powder is spent either way.
    fn use_item(
        &self,
        host: HostSide<'_>,
        event: &mut UseItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return Some(InteractionResult::Success);
        };
        let ids = POWDER.get()?;
        mutate(host, ids, event);
        Some(InteractionResult::SuccessServer)
    }
}

/// The growth powder's `ItemPart`: the jar's `GrowthPowderItem.useOn`.
struct GrowthPowder;

#[mod_api::horizon_part]
impl ItemPart for GrowthPowder {
    /// Dirt becomes grass, water with air above grows a lily pad, and anything else gets one
    /// bone-meal growth; the powder is spent only when the world changed.
    ///
    /// Upstream answers `PASS` unconditionally. Here a `PASS` lets the click fall through and be
    /// re-issued, which runs this handler twice and spends two powders for one growth (measured:
    /// 3 powders became 1 on one click). Answering `SuccessServer` when the powder acted ends the
    /// click after the one growth; a click that grew nothing still passes, so the block's own use
    /// runs exactly as upstream leaves it.
    fn use_on(&self, host: HostSide<'_>, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return Some(InteractionResult::Pass);
        };
        if grow(host, event) {
            Some(InteractionResult::SuccessServer)
        } else {
            Some(InteractionResult::Pass)
        }
    }
}

/// The bark knife's `ItemPart`: the jar's `DruidKnifeItem.useOn`.
struct BarkKnife;

#[mod_api::horizon_part]
impl ItemPart for BarkKnife {
    /// A mapped log or wood block is peeled: its bark drops, the knife takes one wear,
    /// and `barkKnifeBlockStripChance` decides whether the block becomes the stripped
    /// one. Any other block passes, as upstream's `InteractionResult.PASS` does.
    fn use_on(&self, host: HostSide<'_>, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return Some(InteractionResult::Pass);
        };
        if peel(host, event) {
            Some(InteractionResult::SuccessServer)
        } else {
            Some(InteractionResult::Pass)
        }
    }
}

/// `DruidKnifeItem.useOn` on the server: false when the clicked block is not in the
/// jar's maps (nothing happens, nothing is spent).
fn peel(host: &mut dyn ServerHost, event: &UseOnEvent<'_>) -> bool {
    let Some(ids) = KNIFE.get() else {
        return false;
    };
    let Some(player) = host.player(event.player) else {
        return false;
    };
    let Some(level) = player.level(&*host) else {
        return false;
    };
    let Some(state) = level.block_state(&*host, event.pos) else {
        return false;
    };
    let Some(text) = host.block_state_string(state) else {
        return false;
    };
    let (name, _) = split_state(&text);
    let Some(peeling) = runtime::peeling(name) else {
        return false;
    };
    let Some(bark) = runtime::BARKS
        .iter()
        .position(|bark| *bark == peeling.bark)
        .and_then(|index| ids.barks.get(index))
        .copied()
    else {
        return false;
    };
    // `player.spawnAtLocation(barkDrop, 1.0F)`.
    if let Some(stack) = ItemStack::new(bark, 1) {
        let _ = level.pop_resource(host, event.pos, stack);
    }
    // `stack.hurtAndBreak(1, playerIn, slot)`, which does nothing in creative.
    if !player.is_creative(&*host).unwrap_or(false) {
        wear_knife(host, event);
    }
    // `if (level.random.nextDouble() < barkKnifeBlockStripChance)`: the level's own
    // stream, drawn once per peel.
    let chance = chances().bark_strip();
    let draw = level
        .with_random(host, |random| random.next_double())
        .unwrap_or(1.0);
    if runtime::strips(chance, draw) {
        // `strippedState.setValue(AXIS, originalState.getValue(AXIS))`: the log's own
        // axis survives the strip.
        let target = match property(&text, "axis") {
            Some(axis) => format!("{}[axis={axis}]", peeling.stripped),
            None => peeling.stripped.to_owned(),
        };
        if let Some(stripped) = host.block_state_id(&target) {
            let _ = level.set_block(host, event.pos, stripped, update_all());
        }
        // `level.playSound(playerIn, pos, SoundEvents.AXE_STRIP, SoundSource.BLOCKS, 1.0, 1.0)`.
        let at = [
            f64::from(event.pos[0]) + 0.5,
            f64::from(event.pos[1]) + 0.5,
            f64::from(event.pos[2]) + 0.5,
        ];
        level.play_sound(host, AXE_STRIP, at, SoundSource::Blocks, 1.0, 1.0);
    }
    true
}

/// One point of wear on the held knife: the game's own maximum is the bound, and
/// the breaking use empties the stack instead of storing the maximum.
fn wear_knife(host: &mut dyn ServerHost, event: &UseOnEvent<'_>) {
    let Some(max) = host.max_damage(event.stack.item()) else {
        return;
    };
    if max == 0 {
        return;
    }
    let damage = event.stack.damage();
    let place = ItemPlace::PlayerHand {
        player: event.player,
        hand: event.hand,
    };
    let resource = ItemResource::of(event.stack);
    let _ = host.transaction(|host, tx| {
        match runtime::wear(damage, max) {
            Some(next) => {
                place.edit(host, tx, |stack| stack.set_damage(next));
            }
            // The breaking wear: vanilla empties one of the stack.
            None => {
                place.extract(host, tx, &resource, 1);
            }
        }
        Ok::<(), ()>(())
    });
}

/// `MutatingPowderItem.use` on the server: the ray, the box, the recipe and its side effect.
fn mutate(host: &mut dyn ServerHost, ids: &PowderIds, event: &UseItemEvent<'_>) {
    let Some(player) = host.player(event.player) else {
        return;
    };
    let Some(level) = player.level(&*host) else {
        return;
    };
    let entity = player.entity();
    let Some(eye) = entity.eye_position(&*host) else {
        return;
    };
    let Some(rotation) = entity.rotation(&*host) else {
        return;
    };
    let look = look_vector(rotation[0], rotation[1]);
    let target = ray_target(&*host, level, eye, look, runtime::POWDER_REACH);
    let (min, max) = mutation_box(target);
    let Some(entities) = level.entities_in(&*host, min, max) else {
        return;
    };
    let mut items = Vec::new();
    let mut found = Vec::new();
    for candidate in entities {
        let Some(item) = host.item_entity(candidate) else {
            continue;
        };
        let Some(stack) = item.stack(&*host) else {
            continue;
        };
        found.push(stack.item().id(&*host));
        items.push(candidate);
    }
    let effects = effect_ids(&*host, player);
    let base = block_name(&*host, level, target).unwrap_or_default();
    let dimension = level.dimension().id(&*host).unwrap_or_default();
    let below2 =
        block_name(&*host, level, [target[0], target[1] - 2, target[2]]).unwrap_or_default();
    let ring: [String; 8] =
        neighbours(target).map(|pos| block_name(&*host, level, pos).unwrap_or_default());
    let ring: [&str; 8] = ring.each_ref().map(String::as_str);
    let item_refs: Vec<&str> = found.iter().map(String::as_str).collect();
    let effect_refs: Vec<&str> = effects.iter().map(String::as_str).collect();
    let scene = runtime::MutagenScene {
        base: &base,
        dimension: &dimension,
        day_time: level.day_time(&*host).unwrap_or_default(),
        below2: &below2,
        neighbours: ring,
        items: &item_refs,
        effects: &effect_refs,
    };
    let Some(recipe) = runtime::mutation(&scene) else {
        spend(host, event.player, event.hand, event.stack);
        return;
    };
    let Some(state) = host.block_state_id(recipe.result()) else {
        return;
    };
    if !matches!(level.set_block(host, target, state, update_all()), Ok(true)) {
        return;
    }
    // `MutagenRecipe.matches` guarantees the box holds exactly the recipe's inputs, so every
    // entity the scan found is one this mutation consumed.
    for entity in items {
        entity.discard(host);
    }
    crafted(host, ids, player, recipe);
    spend(host, event.player, event.hand, event.stack);
}

/// `MutagenRecipe.onCrafted` for the recipe that matched.
fn crafted(
    host: &mut dyn ServerHost,
    ids: &PowderIds,
    player: PlayerRef,
    recipe: runtime::Mutation,
) {
    match recipe {
        runtime::Mutation::FlareOrchid => {
            // `player.igniteForSeconds(20)`.
            let _ = player
                .entity()
                .set_remaining_fire_ticks(host, FLARE_FIRE_TICKS);
        }
        runtime::Mutation::MidnightBloom => {
            // `player.getPersistentData().putInt(Const.NBT_SKIP_TICKS, 200)`.
            let mut data = player.persistent_data(&*host).unwrap_or_default();
            data.insert(SKIP_TICKS.into(), Tag::Int(200));
            let _ = player.set_persistent_data(host, data);
        }
        runtime::Mutation::RadiantDaisy => {
            // `new MobEffectInstance(MobEffects.BLINDNESS, 1200, 0)`: ambient false, particles and
            // icon shown, as the two-argument constructor leaves them.
            let Some(living) = host.living(player.entity()) else {
                return;
            };
            let effect = ActiveEffect::new(ids.blindness, BLINDNESS_TICKS, 0, false, true, true);
            let _ = living.add_effect(host, &effect);
        }
    }
}

/// `GrowthPowderItem.useOn` on the server.
fn grow(host: &mut dyn ServerHost, event: &UseOnEvent<'_>) -> bool {
    let Some(player) = host.player(event.player) else {
        return false;
    };
    let Some(level) = player.level(&*host) else {
        return false;
    };
    let grew = grow_at(host, level, event.pos);
    if grew {
        spend(host, event.player, event.hand, event.stack);
    }
    grew
}

/// `GrowthPowderItem.applyGrowthHere`: dirt to grass, water to a lily pad, anything
/// else one bone-meal growth. Shared by the powder and the grower standing stone.
fn grow_at(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> bool {
    let above = [pos[0], pos[1] + 1, pos[2]];
    let block = block_name(host, level, pos).unwrap_or_default();
    let over = block_name(host, level, above).unwrap_or_default();
    match runtime::growth(&block, &over) {
        Some(runtime::Growth::Grass) => set(host, level, pos, "minecraft:grass_block"),
        // Upstream places the lily pad and then falls out to `return false`, so the powder is
        // never spent and one powder grows lily pads forever. The port returns success.
        Some(runtime::Growth::LilyPad) => set(host, level, above, "minecraft:lily_pad"),
        // `state.randomTick` on a bonemealable block, as the closest supported API: `bone_meal`
        // refuses a block that cannot grow and reports whether something did.
        None => level.bone_meal(host, pos),
    }
}

/// Write `id` at `pos` with vanilla's `setBlockAndUpdate` flags; whether it changed.
fn set(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], id: &str) -> bool {
    let Some(state) = host.block_state_id(id) else {
        return false;
    };
    matches!(level.set_block(host, pos, state, update_all()), Ok(true))
}

/// `Block.UPDATE_ALL`: `setBlockAndUpdate`'s flags (`NEIGHBORS | CLIENTS`).
fn update_all() -> BlockUpdateFlags {
    BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS
}

/// Keyed by item: `stack.shrink(1)`, unless the player is creative (`ItemPlace::extract` gives
/// without losing any for a creative player).
fn spend(host: &mut dyn ServerHost, player: u128, hand: Hand, stack: &ItemStack) {
    let place = ItemPlace::PlayerHand { player, hand };
    let resource = ItemResource::of(stack);
    let _ = host.transaction(|host, tx| {
        place.extract(host, tx, &resource, 1);
        Ok::<(), ()>(())
    });
}

/// The block the powder's stepped ray names: the first non-air sample, or the last sample when
/// the four blocks are empty (`RootsUtil.getRayTrace`). `reach` is in blocks; the jar asks 4 for
/// the powder and `4 + 2 * size` for the lilac.
fn ray_target(
    host: &dyn Host,
    level: LevelRef,
    eye: [f64; 3],
    look: [f64; 3],
    reach: u32,
) -> [i32; 3] {
    let mut last = [0, 0, 0];
    for pos in runtime::ray_steps(eye, look, reach) {
        last = pos;
        let Some(state) = level.block_state(host, pos) else {
            continue;
        };
        let Some(text) = host.block_state_string(state) else {
            continue;
        };
        if split_state(&text).0 != "minecraft:air" {
            return pos;
        }
    }
    last
}

/// The id of the block at `pos`, without its properties.
fn block_name(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> Option<String> {
    let state = level.block_state(host, pos)?;
    let text = host.block_state_string(state)?;
    Some(split_state(&text).0.to_owned())
}

/// The ids of the effects `player` carries.
fn effect_ids(host: &dyn Host, player: PlayerRef) -> Vec<String> {
    let Some(living) = host.living(player.entity()) else {
        return Vec::new();
    };
    let Some(effects) = living.effects(host) else {
        return Vec::new();
    };
    effects
        .into_iter()
        .map(|effect| effect.id.id(host))
        .collect()
}

/// `LivingEntity.getLookAngle()` from the entity's rotation in degrees.
fn look_vector(yaw: f32, pitch: f32) -> [f64; 3] {
    let yaw = f64::from(yaw).to_radians();
    let pitch = f64::from(pitch).to_radians();
    let flat = pitch.cos();
    [-yaw.sin() * flat, -pitch.sin(), yaw.cos() * flat]
}

/// The eight horizontal neighbours, in the order upstream tests them:
/// east, west, north, south, east+north, west+south, north+west, south+east.
fn neighbours(pos: [i32; 3]) -> [[i32; 3]; 8] {
    let [x, y, z] = pos;
    [
        [x + 1, y, z],
        [x - 1, y, z],
        [x, y, z - 1],
        [x, y, z + 1],
        [x + 1, y, z - 1],
        [x - 1, y, z + 1],
        [x - 1, y, z - 1],
        [x + 1, y, z + 1],
    ]
}

/// `MutatingPowderItem`'s item-entity box: `pos ± 2` on each axis (`pos - 2 .. pos + 3`).
fn mutation_box(pos: [i32; 3]) -> ([f64; 3], [f64; 3]) {
    let at = |axis: usize| f64::from(pos[axis]);
    let low = runtime::MUTATION_BOX;
    let high = runtime::MUTATION_BOX + 1.0;
    (
        [at(0) - low, at(1) - low, at(2) - low],
        [at(0) + high, at(1) + high, at(2) + high],
    )
}

/// The config in force, or the jar's defaults before (or without) a load.
fn chances() -> runtime::Chances {
    CHANCES
        .lock()
        .map(|guard| guard.unwrap_or_default())
        .unwrap_or_default()
}

/// Takes the text the game loaded for this mod's config file.
fn loaded(text: &str) {
    if let Ok(mut guard) = CHANCES.lock() {
        *guard = Some(runtime::Chances::from_toml(text));
    }
}

/// A block state string (`minecraft:wheat[age=7]`) as the rules want it: the block's id and its
/// `age` property when it has one.
fn split_state(text: &str) -> (&str, Option<u8>) {
    let Some((name, properties)) = text.split_once('[') else {
        return (text, None);
    };
    let age = properties
        .trim_end_matches(']')
        .split(',')
        .find_map(|property| {
            let (key, value) = property.split_once('=')?;
            (key == "age").then(|| value.parse::<u8>().ok())?
        });
    (name, age)
}

/// One property of a block state string (`minecraft:oak_log[axis=z]`), when it has it.
fn property<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    text.split_once('[')?
        .1
        .trim_end_matches(']')
        .split(',')
        .find_map(|pair| {
            let (name, value) = pair.split_once('=')?;
            (name == key).then_some(value)
        })
}

/// The `amount` a `rootsclassic:heal` effect payload carries. The JSON's number arrives as a
/// `Double` or an `Int`; every numeric tag is accepted and a missing one heals nothing.
fn heal_amount(data: &Tag) -> f32 {
    match data.get("amount") {
        Some(Tag::Double(bits)) => f64::from_bits(*bits) as f32,
        Some(Tag::Float(bits)) => f32::from_bits(*bits),
        Some(Tag::Int(value)) => *value as f32,
        Some(Tag::Long(value)) => *value as f32,
        Some(Tag::Short(value)) => f32::from(*value),
        Some(Tag::Byte(value)) => f32::from(*value),
        _ => 0.0,
    }
}

/// The file NeoForge generates for the jar's common config, key for key, for the keys this slice
/// reads. The comments are the jar's own.
fn default_config(chances: runtime::Chances) -> String {
    format!(
        "\
# Settings related to actual gameplay-affecting features
[items]
\t# Old Roots will drop from tall grass with a 1/oldRootDropChance probability
\toldRootDropChance = {}
\t# Verdant Sprigs will drop from grown crops with a 1/verdantSprigDropChance probability
\tverdantSprigDropChance = {}
\t# Infernal Bulbs will drop from nether wart with a 1/infernalBulbDropChance probability
\tinfernalStemDropChance = {}
\t# Dragon's Eyes will drop from chorus flowers with a 1/dragonsEyeDropChance probability
\tdragonsEyeDropChance = {}
\t# Berries will drop from oak leaves with a 1/berriesDropChance probability
\tberriesDropChance = {}
\t# Chance that the bark knife will strip the log, 1 is always strip on first harvest
\tbarkKnifeBlockStripChance = {}
[magic]
\t# The number of uses an unmodified staff will have upon being crafted
\tstaffUses = 65
\t# The number of additional uses each efficiency modifier gives
\tefficiencyBonusUses = 32
\t# Whether or not damaging spells can affect players
\tdisablePVP = false
\t# Number of ticks between each mana regeneration (20 ticks = 1 second)
\tticksPerManaRegen = 15
\t# Number of basic uses for one spell staff
\tstaffUsesBasic = {}
\t# Number of uses added by each efficiency level on a spell
\tstaffUsesEfficiency = {}
",
        chances.old_root(),
        chances.verdant_sprig(),
        chances.infernal_bulb(),
        chances.dragons_eye(),
        chances.berries(),
        chances.bark_strip(),
        chances.staff_uses_basic(),
        chances.staff_uses_efficiency(),
    )
}

// ---------------------------------------------------------------------------
// Slice 4 - the mortar, the pestle and the component recipes.

/// The mortar's clicks: insert the held item, drop the last one with an empty
/// hand, or grind with the pestle.
struct MortarClick;

#[mod_api::horizon_part]
impl BlockPart for MortarClick {
    /// `MortarBlockEntity.activate`: an empty hand drops the last item, the
    /// pestle grinds, anything else is inserted (one item, one slot).
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        let level = host.level(host.dimension())?;
        if block_at(&*host, level, click.pos) != MORTAR {
            return None;
        }
        let entity = host.block_entity(level, click.pos)?;
        let held = click.stack?;
        if held.item().id(&*host) == PESTLE {
            return Some(activate(host, level, entity, click.pos, click.player));
        }
        match insert(host, entity, click, held) {
            Some(()) => Some(InteractionResult::SuccessServer),
            // Upstream answers PASS_TO_DEFAULT and the engine then runs the
            // empty-hand path for a main-hand click (a platform difference: a
            // refused click would drop a slot). An explicit PASS keeps the
            // item's own use and never reaches that path.
            None => Some(InteractionResult::Pass),
        }
    }

    /// The empty-hand click: pop the highest filled slot at the block. The
    /// engine also offers this path after a refused main-hand click, so a
    /// non-empty hand is refused here and only a truly empty one drops.
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        if click.stack.is_some() {
            return Some(InteractionResult::Pass);
        }
        let level = host.level(host.dimension())?;
        if block_at(&*host, level, click.pos) != MORTAR {
            return None;
        }
        let entity = host.block_entity(level, click.pos)?;
        drop_last(host, level, entity, click.pos)
    }
}

/// The mortar's block entity: a plain container, nothing ticking.
struct MortarEntity;

#[mod_api::horizon_part]
impl BlockPart for MortarEntity {}

#[mod_api::horizon_part]
impl BlockEntityPart for MortarEntity {
    /// A fresh mortar starts with an empty compound; its eight slots are the
    /// container's.
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }
}

/// The mortar's eight slots as stacks (an unreadable slot reads empty).
fn slots(host: &dyn Host, entity: BlockEntityRef) -> [Option<ItemStack>; runtime::MORTAR_SLOTS] {
    std::array::from_fn(|slot| {
        u32::try_from(slot)
            .ok()
            .and_then(|slot| entity.item_slot(host, slot).ok().flatten())
    })
}

/// The ids of a mortar's slots, an empty slot as "".
fn slot_ids(host: &dyn Host, stacks: &[Option<ItemStack>]) -> Vec<String> {
    stacks
        .iter()
        .map(|stack| {
            stack
                .as_ref()
                .map(|stack| stack.item().id(host))
                .unwrap_or_default()
        })
        .collect()
}

/// `MortarBlockEntity.tryInsertItem`: one item of the held stack into the first
/// free slot, if the mortar takes it. The hand and the slot change in one
/// transaction, so a refused write spends nothing.
fn insert(
    host: &mut dyn ServerHost,
    entity: BlockEntityRef,
    click: &BlockClick<'_>,
    held: &ItemStack,
) -> Option<()> {
    let stacks = slots(&*host, entity);
    let names = slot_ids(&*host, &stacks);
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    let held_id = held.item().id(&*host);
    if !runtime::can_insert(&held_id, &names) {
        return None;
    }
    let slot = u32::try_from(runtime::empty_slot(&names)?).ok()?;
    let mut one = held.clone();
    one.set_count(1).ok()?;
    let place = ItemPlace::PlayerHand {
        player: click.player,
        hand: click.hand,
    };
    let resource = ItemResource::of(held);
    host.transaction(|host, tx| {
        if place.extract(host, tx, &resource, 1) == 0 {
            return Err(());
        }
        entity
            .set_item_slot(host, tx, slot, Some(one))
            .map_err(|_| ())?;
        entity.set_changed(host).map_err(|_| ())?;
        Ok::<(), ()>(())
    })
    .ok()?;
    Some(())
}

/// `MortarBlockEntity.tryDropSingleItem`: pop the highest filled slot at the
/// block, then empty it.
fn drop_last(
    host: &mut dyn ServerHost,
    level: LevelRef,
    entity: BlockEntityRef,
    pos: [i32; 3],
) -> Option<InteractionResult> {
    let stacks = slots(&*host, entity);
    let names = slot_ids(&*host, &stacks);
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    let slot = runtime::last_slot(&names)?;
    let stack = stacks[slot].clone()?;
    level.pop_resource(host, pos, stack).ok()?;
    let slot = u32::try_from(slot).ok()?;
    host.transaction(|host, tx| {
        entity.set_item_slot(host, tx, slot, None).map_err(|_| ())?;
        entity.set_changed(host).map_err(|_| ())?;
        Ok::<(), ()>(())
    })
    .ok()?;
    Some(InteractionResult::SuccessServer)
}

/// `MortarBlockEntity.tryActivateRecipe`: a pestle click.
///
/// No recipe matching: the jar's `rootsclassic.mortar.invalid` message, and the
/// click falls through (`PASS`; upstream's `PASS_TO_DEFAULT`). A matched recipe
/// that needs a mixin (all of them, by default) with no root in the mortar:
/// `rootsclassic.mortar.mixin`, also a fall-through. Otherwise the assembled
/// powder drops at the block and every slot is cleared.
fn activate(
    host: &mut dyn ServerHost,
    level: LevelRef,
    entity: BlockEntityRef,
    pos: [i32; 3],
    player: u128,
) -> InteractionResult {
    let Some(ids) = MORTAR_IDS.get() else {
        return InteractionResult::Pass;
    };
    let stacks = slots(&*host, entity);
    let names = slot_ids(&*host, &stacks);
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    let Some(recipe) = runtime::matching(&names) else {
        say(host, player, "Invalid recipe for the mortar");
        return InteractionResult::Pass;
    };
    if runtime::modifier_capacity(&names) < 0 {
        say(host, player, "This spell needs a root modifier");
        return InteractionResult::Pass;
    }
    let modifiers = runtime::spell_modifiers(&names);
    let Some(base) = ItemStack::new(ids.powder, 1) else {
        return InteractionResult::Pass;
    };
    let Some(component) = ComponentId::new("minecraft:custom_data") else {
        return InteractionResult::Pass;
    };
    let spell = Tag::compound([
        ("effect", Tag::String(recipe.effect.into())),
        ("potency", Tag::Int(modifiers.potency)),
        ("efficiency", Tag::Int(modifiers.efficiency)),
        ("size", Tag::Int(modifiers.size)),
    ]);
    let Ok(resource) = ItemResource::of(&base).with_component(
        &*host,
        &component,
        Tag::compound([("rootsclassic:spell", spell)]),
    ) else {
        return InteractionResult::Pass;
    };
    let Some(output) = resource.to_stack(1) else {
        return InteractionResult::Pass;
    };
    if level.pop_resource(host, pos, output).is_err() {
        return InteractionResult::Pass;
    }
    let cleared = host.transaction(|host, tx| {
        for slot in 0..runtime::MORTAR_SLOTS {
            let slot = u32::try_from(slot).unwrap_or(u32::MAX);
            entity.set_item_slot(host, tx, slot, None).map_err(|_| ())?;
        }
        entity.set_changed(host).map_err(|_| ())?;
        Ok::<(), ()>(())
    });
    if cleared.is_err() {
        return InteractionResult::Pass;
    }
    InteractionResult::SuccessServer
}

/// `player.displayClientMessage(line, true)`: the action bar.
fn say(host: &mut dyn ServerHost, player: u128, line: &str) {
    let Some(player) = host.player(player) else {
        return;
    };
    let _ = player.action_bar(host, Text::literal(line));
}

/// The id of the block at `pos`, or "" when the level will not answer.
fn block_at(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> String {
    level
        .block(host, pos)
        .map(|block| block.id(host))
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_state_string_yields_its_id_and_age() {
        assert_eq!(
            split_state("minecraft:wheat[age=7]"),
            ("minecraft:wheat", Some(7))
        );
        assert_eq!(
            split_state("minecraft:beetroots[age=3]"),
            ("minecraft:beetroots", Some(3))
        );
        assert_eq!(
            split_state("minecraft:oak_leaves[distance=7,persistent=true]"),
            ("minecraft:oak_leaves", None)
        );
        assert_eq!(split_state("minecraft:stone"), ("minecraft:stone", None));
        assert_eq!(
            split_state("minecraft:carrots[age=0]"),
            ("minecraft:carrots", Some(0))
        );
    }

    #[test]
    fn an_age_outside_a_byte_is_no_age() {
        // A property the rules cannot use must read as absent, not as a wrong age.
        assert_eq!(split_state("minecraft:wheat[age=999]").1, None);
    }

    #[test]
    fn a_state_string_yields_any_named_property() {
        assert_eq!(property("minecraft:oak_log[axis=z]", "axis"), Some("z"));
        assert_eq!(property("minecraft:oak_log", "axis"), None);
        assert_eq!(
            property("minecraft:oak_stairs[facing=east,half=bottom]", "half"),
            Some("bottom")
        );
        assert_eq!(property("minecraft:oak_log[axis=y]", "age"), None);
    }

    #[test]
    fn the_heal_amount_comes_from_the_effect_payload() {
        let double = Tag::compound([("amount", Tag::Double(2.0f64.to_bits()))]);
        assert_eq!(heal_amount(&double), 2.0);
        let int = Tag::compound([("amount", Tag::Int(5))]);
        assert_eq!(heal_amount(&int), 5.0);
        let float = Tag::compound([("amount", Tag::Float(1.5f32.to_bits()))]);
        assert_eq!(heal_amount(&float), 1.5);
        assert_eq!(heal_amount(&Tag::compound([("other", Tag::Int(1))])), 0.0);
        assert_eq!(heal_amount(&Tag::Int(3)), 0.0);
    }

    #[test]
    fn the_default_config_reads_back_as_the_defaults() {
        // The file the game writes must parse into the values it was written from.
        let text = default_config(runtime::Chances::default());
        assert_eq!(
            runtime::Chances::from_toml(&text),
            runtime::Chances::default()
        );
        assert_eq!(runtime::CONFIG_FILE, "rootsclassic-common.toml");
    }

    #[test]
    fn a_loaded_config_overrides_the_defaults() {
        loaded("[items]\noldRootDropChance = 2\nberriesDropChance = 0\n");
        let loaded_chances = chances();
        assert_eq!(loaded_chances.old_root(), 2);
        assert_eq!(loaded_chances.berries(), 0);
        assert_eq!(
            loaded_chances.verdant_sprig(),
            30,
            "an unread key keeps its default"
        );
        loaded("");
        assert_eq!(chances(), runtime::Chances::default());
    }

    #[test]
    fn the_eight_neighbours_are_the_horizontal_ring_in_upstream_order() {
        assert_eq!(
            neighbours([10, 64, 10]),
            [
                [11, 64, 10],
                [9, 64, 10],
                [10, 64, 9],
                [10, 64, 11],
                [11, 64, 9],
                [9, 64, 11],
                [9, 64, 9],
                [11, 64, 11],
            ]
        );
    }

    #[test]
    fn the_mutation_box_is_the_five_block_cube() {
        // `new AABB(pos - 2, pos + 3)` is five blocks across, inclusive of both corners.
        assert_eq!(
            mutation_box([10, 64, 10]),
            ([8.0, 62.0, 8.0], [13.0, 67.0, 13.0])
        );
    }

    #[test]
    fn the_look_vector_follows_the_rotation() {
        let close =
            |got: [f64; 3], want: [f64; 3]| got.iter().zip(want).all(|(a, b)| (a - b).abs() < 1e-9);
        // Yaw 0, pitch 0 looks along +Z.
        assert!(close(look_vector(0.0, 0.0), [0.0, 0.0, 1.0]));
        // Yaw 90 looks along -X, as vanilla's `getLookAngle` does.
        assert!(close(look_vector(90.0, 0.0), [-1.0, 0.0, 0.0]));
        // Pitch 90 looks straight down.
        assert!(close(look_vector(0.0, 90.0), [0.0, -1.0, 0.0]));
    }
}

// ---------------------------------------------------------------------------
// Slice 5 - the altar, the rituals, the braziers and the standing stones.
//
// Upstream: `block/altar/{AltarBlock,AltarBlockEntity}`, `block/brazier/*`,
// `ritual/{RitualPillars,RitualRegistry,RitualEffect}` and `rituals/*`,
// `recipe/RitualRecipe`, and the ten `*StandingStone*` blocks and tiles. The
// rules that choose a ritual live in [`runtime`]; this section is the glue.

/// The altar: the ritual station, three one-item slots.
const ALTAR: &str = "rootsclassic:altar";
/// The altar's block entity type path.
const ALTAR_TYPE: &str = "altar";
/// The altar's slots (`new ItemStackHandler(3)`, stack limit 1).
const ALTAR_SLOTS: usize = 3;
/// The saved ticks left of the running ritual (`AltarBlockEntity.progress`).
const ALTAR_PROGRESS: &str = "progress";
/// The saved id of the running ritual.
const ALTAR_RITUAL: &str = "ritual";
/// The saved incenses the ritual started with.
const ALTAR_INCENSES: &str = "incenses";

/// The brazier: one incense slot that can burn.
const BRAZIER: &str = "rootsclassic:brazier";
/// The brazier's block entity type path.
const BRAZIER_TYPE: &str = "brazier";
/// The jar's `burning` flag and its `progress`.
const BRAZIER_BURNING: &str = "burning";
const BRAZIER_PROGRESS: &str = "progress";
/// `BrazierBlockEntity.TOTAL_BURN_TIME`.
const BRAZIER_BURN_TICKS: i32 = 2400;
/// A tick counter every block entity of this slice keeps in its compound.
const TICKER: &str = "ticker";

/// `RitualPillars.INCENSE_RADIUS`: braziers within 4 blocks on the altar's level.
const INCENSE_RADIUS: i32 = 4;

/// The flint and steel that lights a brazier.
const FLINT_AND_STEEL: &str = "minecraft:flint_and_steel";
/// The two stones the ritual patterns name.
const MUNDANE_STONE: &str = "rootsclassic:mundane_standing_stone";
const ATTUNED_STONE: &str = "rootsclassic:attuned_standing_stone";

/// `minecraft:wool`'s members: the one item tag a carried ritual recipe uses.
/// The host exposes no item-tag query, so the tag's vanilla members are here.
const WOOL: [&str; 16] = [
    "minecraft:white_wool",
    "minecraft:orange_wool",
    "minecraft:magenta_wool",
    "minecraft:light_blue_wool",
    "minecraft:yellow_wool",
    "minecraft:lime_wool",
    "minecraft:pink_wool",
    "minecraft:gray_wool",
    "minecraft:light_gray_wool",
    "minecraft:cyan_wool",
    "minecraft:purple_wool",
    "minecraft:blue_wool",
    "minecraft:brown_wool",
    "minecraft:green_wool",
    "minecraft:red_wool",
    "minecraft:black_wool",
];

/// The tag resolver the ritual rules take.
fn in_tag(tag: &str, id: &str) -> bool {
    tag == "minecraft:wool" && WOOL.contains(&id)
}

/// What one standing stone's block entity is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum StoneKind {
    Accelerator,
    Aesthetic,
    Entangler,
    Grower,
    Healer,
}

/// The ten stones: block id, block entity path ("" when the jar has none), the kind.
const STONES: [(&str, &str, Option<StoneKind>); 10] = [
    (
        "rootsclassic:accelerator_standing_stone",
        "accelerator_standing_stone",
        Some(StoneKind::Accelerator),
    ),
    (
        "rootsclassic:aesthetic_standing_stone",
        "aesthetic_standing_stone",
        Some(StoneKind::Aesthetic),
    ),
    ("rootsclassic:attuned_standing_stone", "", None),
    (
        "rootsclassic:entangler_standing_stone",
        "entangler_standing_stone",
        Some(StoneKind::Entangler),
    ),
    (
        "rootsclassic:grower_standing_stone",
        "grower_standing_stone",
        Some(StoneKind::Grower),
    ),
    (
        "rootsclassic:healer_standing_stone",
        "healer_standing_stone",
        Some(StoneKind::Healer),
    ),
    // Not carried: the igniter lights entities on fire, which the pin has no helper for.
    ("rootsclassic:igniter_standing_stone", "", None),
    ("rootsclassic:mundane_standing_stone", "", None),
    // Not carried: the repulsor and the vacuum move item entities, which the pin cannot write.
    ("rootsclassic:repulsor_standing_stone", "", None),
    ("rootsclassic:vacuum_standing_stone", "", None),
];

/// The three aura effects the stones give, resolved at registration.
struct StoneEffects {
    speed: EffectKey,
    slowness: EffectKey,
    regeneration: EffectKey,
}

static STONE_EFFECTS: OnceLock<StoneEffects> = OnceLock::new();

/// The altar's clicks: insert an item, withdraw one, or start a ritual.
struct AltarClick;

#[mod_api::horizon_part]
impl BlockPart for AltarClick {
    /// `AltarBlockEntity.activate` with a held item: one item into the first
    /// free slot while no ritual runs.
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        let level = host.level(host.dimension())?;
        if block_at(&*host, level, click.pos) != ALTAR {
            return None;
        }
        let entity = host.block_entity(level, click.pos)?;
        let held = click.stack?;
        let progress = read_int(&block_data(host, entity), ALTAR_PROGRESS);
        if progress > 0 {
            return Some(InteractionResult::Pass);
        }
        let stacks: [Option<ItemStack>; ALTAR_SLOTS] = slot_stacks(host, entity);
        let names = slot_ids(&*host, &stacks);
        let names: Vec<&str> = names.iter().map(String::as_str).collect();
        let Some(slot) = runtime::altar_slot(&names) else {
            return Some(InteractionResult::Pass);
        };
        let Ok(slot) = u32::try_from(slot) else {
            return Some(InteractionResult::Pass);
        };
        match insert_slot(host, entity, slot, click, held) {
            Some(()) => Some(InteractionResult::SuccessServer),
            None => Some(InteractionResult::Pass),
        }
    }

    /// The empty-hand click: sneak starts a ritual, a plain one pops the last
    /// slot.
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        if click.stack.is_some() {
            return Some(InteractionResult::Pass);
        }
        let level = host.level(host.dimension())?;
        if block_at(&*host, level, click.pos) != ALTAR {
            return None;
        }
        let entity = host.block_entity(level, click.pos)?;
        let sneak = host
            .player(click.player)
            .and_then(|player| player.is_secondary_use_active(host))
            .unwrap_or(false);
        let progress = read_int(&block_data(host, entity), ALTAR_PROGRESS);
        if progress > 0 {
            return Some(InteractionResult::Pass);
        }
        if sneak {
            Some(start_ritual(host, level, entity, click.pos, click.player))
        } else {
            withdraw(host, level, entity, click.pos)
        }
    }
}

/// The altar's block entity: runs the ritual it was started with.
struct AltarEntity;

#[mod_api::horizon_part]
impl BlockPart for AltarEntity {}

#[mod_api::horizon_part]
impl BlockEntityPart for AltarEntity {
    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::new())
    }

    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// `AltarBlockEntity.serverTick`: one tick off the progress, and at zero the
    /// effect runs and the altar empties.
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let Some(level) = level_in_place(host) else {
            *event.reply = BlockEntityTickReply::Unchanged;
            return;
        };
        let progress = read_int(&event.entity.nbt, ALTAR_PROGRESS);
        if progress <= 0 {
            *event.reply = BlockEntityTickReply::Unchanged;
            return;
        }
        let next = progress - 1;
        write_int(&mut event.entity.nbt, ALTAR_PROGRESS, next);
        if next > 0 {
            return;
        }
        let id = read_string(&event.entity.nbt, ALTAR_RITUAL);
        let incenses = read_strings(&event.entity.nbt, ALTAR_INCENSES);
        if let Some(ritual) = runtime::ritual_by_id(&id) {
            run_ritual(host, level, event.pos, ritual, &incenses);
        }
        event.entity.items.fill(None);
        write_string(&mut event.entity.nbt, ALTAR_RITUAL, "");
        event
            .entity
            .nbt
            .insert(ALTAR_INCENSES.into(), Tag::List(Vec::new()));
    }
}

/// The brazier's clicks: add incense, light it, take it back, put it out.
struct BrazierClick;

#[mod_api::horizon_part]
impl BlockPart for BrazierClick {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        let level = host.level(host.dimension())?;
        if block_at(&*host, level, click.pos) != BRAZIER {
            return None;
        }
        let entity = host.block_entity(level, click.pos)?;
        let held = click.stack?;
        let has_item = entity.item_slot(&*host, 0).ok().flatten().is_some();
        if held.item().id(&*host) == FLINT_AND_STEEL {
            if !has_item {
                return Some(InteractionResult::Pass);
            }
            let mut lit = Compound::new();
            lit.insert(BRAZIER_BURNING.into(), Tag::Byte(1));
            lit.insert(BRAZIER_PROGRESS.into(), Tag::Int(BRAZIER_BURN_TICKS));
            let _ = entity.merge_data(host, lit);
            say(host, click.player, "Brazier is now burning");
            return Some(InteractionResult::SuccessServer);
        }
        if has_item {
            return Some(InteractionResult::Pass);
        }
        match insert_slot(host, entity, 0, click, held) {
            Some(()) => {
                say(host, click.player, "Item added");
                Some(InteractionResult::SuccessServer)
            }
            None => Some(InteractionResult::Pass),
        }
    }

    /// The jar's empty-hand branches (`BrazierBlockEntity.activate`), read
    /// through one tested rule: a plain click takes an unlit brazier's incense
    /// back, a sneak click on one only shows its name but puts a burning one
    /// out, and a plain click on a burning brazier does nothing.
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        if click.stack.is_some() {
            return Some(InteractionResult::Pass);
        }
        let level = host.level(host.dimension())?;
        if block_at(&*host, level, click.pos) != BRAZIER {
            return None;
        }
        let entity = host.block_entity(level, click.pos)?;
        let sneak = host
            .player(click.player)
            .and_then(|player| player.is_secondary_use_active(host))
            .unwrap_or(false);
        let burning = read_burning(&block_data(host, entity));
        let held = entity.item_slot(&*host, 0).ok().flatten();
        match runtime::brazier_empty_hand(burning, held.is_some(), sneak) {
            runtime::BrazierAction::Extinguish => {
                let mut off = Compound::new();
                off.insert(BRAZIER_BURNING.into(), Tag::Byte(0));
                off.insert(BRAZIER_PROGRESS.into(), Tag::Int(0));
                let _ = entity.merge_data(host, off);
                say(host, click.player, "Not Burning");
                Some(InteractionResult::SuccessServer)
            }
            runtime::BrazierAction::Inspect => {
                if let Some(held) = held {
                    let name = held.item().id(&*host);
                    say(host, click.player, &name);
                }
                Some(InteractionResult::SuccessServer)
            }
            runtime::BrazierAction::Drop => {
                let held = held?;
                level.pop_resource(host, click.pos, held).ok()?;
                host.transaction(|host, tx| {
                    entity.set_item_slot(host, tx, 0, None).map_err(|_| ())?;
                    entity.set_changed(host).map_err(|_| ())?;
                    Ok::<(), ()>(())
                })
                .ok()?;
                say(host, click.player, "Empty");
                Some(InteractionResult::SuccessServer)
            }
            runtime::BrazierAction::Nothing => Some(InteractionResult::Pass),
        }
    }
}

/// The brazier's block entity: burns its incense down.
struct BrazierEntity;

#[mod_api::horizon_part]
impl BlockPart for BrazierEntity {}

#[mod_api::horizon_part]
impl BlockEntityPart for BrazierEntity {
    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::new())
    }

    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// `BrazierBlockEntity.serverTick`: the burn counter runs down and clears
    /// the flag at zero.
    fn block_entity_tick(&self, _host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let progress = read_int(&event.entity.nbt, BRAZIER_PROGRESS);
        if progress <= 0 {
            *event.reply = BlockEntityTickReply::Unchanged;
            return;
        }
        let next = progress - 1;
        write_int(&mut event.entity.nbt, BRAZIER_PROGRESS, next);
        if next == 0 {
            event
                .entity
                .nbt
                .insert(BRAZIER_BURNING.into(), Tag::Byte(0));
        }
    }
}

/// A standing stone's block entity: the aura stones tick their effect.
struct StoneEntity(StoneKind);

#[mod_api::horizon_part]
impl BlockPart for StoneEntity {}

#[mod_api::horizon_part]
impl BlockEntityPart for StoneEntity {
    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::new())
    }

    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let Some(level) = level_in_place(host) else {
            *event.reply = BlockEntityTickReply::Unchanged;
            return;
        };
        let ticker = read_int(&event.entity.nbt, TICKER).wrapping_add(1);
        write_int(&mut event.entity.nbt, TICKER, ticker);
        let period = if self.0 == StoneKind::Grower { 100 } else { 20 };
        if ticker % period != 0 {
            return;
        }
        let Some(effects) = STONE_EFFECTS.get() else {
            return;
        };
        match self.0 {
            StoneKind::Accelerator => {
                aura(host, level, event.pos, effects.speed, 500, 1);
            }
            StoneKind::Entangler => {
                aura(host, level, event.pos, effects.slowness, 25, 1);
            }
            StoneKind::Healer => {
                aura(host, level, event.pos, effects.regeneration, 500, 1);
            }
            StoneKind::Grower => grower(host, level, event.pos),
            StoneKind::Aesthetic => {}
        }
    }
}

/// The aesthetic stone's click: dyes add to its saved colour, bone meal clears it.
struct AestheticClick;

#[mod_api::horizon_part]
impl BlockPart for AestheticClick {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        let level = host.level(host.dimension())?;
        if block_at(&*host, level, click.pos) != "rootsclassic:aesthetic_standing_stone" {
            return None;
        }
        let entity = host.block_entity(level, click.pos)?;
        let held = click.stack?;
        let id = held.item().id(&*host);
        let data = block_data(host, entity);
        let mut next = Compound::new();
        let amount = 5;
        let clamp = |value: i32| (value + amount).min(255);
        let red = read_int(&data, "red");
        let green = read_int(&data, "green");
        let blue = read_int(&data, "blue");
        match id.as_str() {
            "minecraft:red_dye" | "minecraft:rose_bush" | "minecraft:poppy" if red < 255 => {
                next.insert("red".into(), Tag::Int(clamp(red)));
            }
            "minecraft:green_dye" | "minecraft:cactus" if green < 255 => {
                next.insert("green".into(), Tag::Int(clamp(green)));
            }
            "minecraft:blue_dye" | "minecraft:lapis_lazuli" if blue < 255 => {
                next.insert("blue".into(), Tag::Int(clamp(blue)));
            }
            "minecraft:white_dye" | "minecraft:bone_meal" => {
                next.insert("red".into(), Tag::Int(0));
                next.insert("green".into(), Tag::Int(0));
                next.insert("blue".into(), Tag::Int(0));
            }
            _ => {}
        }
        if next.is_empty() {
            return Some(InteractionResult::SuccessServer);
        }
        let _ = entity.merge_data(host, next);
        Some(InteractionResult::SuccessServer)
    }
}

/// The level the server ticks now, as the fallback-leg ladders find it.
fn level_in_place(host: &dyn ServerHost) -> Option<LevelRef> {
    host.levels()
        .list_levels()
        .into_iter()
        .find(|level| level.in_place(&*host))
}

/// A block entity's saved compound, empty when it will not answer.
fn block_data(host: &dyn Host, entity: BlockEntityRef) -> Compound {
    entity.data(host).unwrap_or_default()
}

fn tag_of<'a>(nbt: &'a Compound, key: &str) -> Option<&'a Tag> {
    let units: Vec<u16> = key.encode_utf16().collect();
    nbt.iter()
        .find(|(name, _)| name.0 == units)
        .map(|(_, tag)| tag)
}

/// Remove a compound field by its UTF-8 key (the map is keyed by Java's
/// UTF-16 `JavaString`): take the key from the map first, then remove by it.
fn remove_key(nbt: &mut Compound, key: &str) -> Option<Tag> {
    let units: Vec<u16> = key.encode_utf16().collect();
    let found = nbt
        .iter()
        .find(|(name, _)| name.0 == units)
        .map(|(name, _)| name.clone());
    found.and_then(|name| nbt.remove(&name))
}

fn read_int(nbt: &Compound, key: &str) -> i32 {
    match tag_of(nbt, key) {
        Some(Tag::Int(value)) => *value,
        _ => 0,
    }
}

fn write_int(nbt: &mut Compound, key: &str, value: i32) {
    nbt.insert(key.into(), Tag::Int(value));
}

fn read_string(nbt: &Compound, key: &str) -> String {
    match tag_of(nbt, key) {
        Some(Tag::String(value)) => value.to_string_lossy(),
        _ => String::new(),
    }
}

fn write_string(nbt: &mut Compound, key: &str, value: &str) {
    nbt.insert(key.into(), Tag::String(value.into()));
}

fn read_strings(nbt: &Compound, key: &str) -> Vec<String> {
    match tag_of(nbt, key) {
        Some(Tag::List(items)) => items
            .iter()
            .filter_map(|item| match item {
                Tag::String(value) => Some(value.to_string_lossy()),
                _ => None,
            })
            .collect(),
        _ => Vec::new(),
    }
}

/// The jar's `burning` boolean, saved as an NBT byte.
fn read_burning(nbt: &Compound) -> bool {
    matches!(tag_of(nbt, BRAZIER_BURNING), Some(Tag::Byte(value)) if *value != 0)
}

/// A block entity's slots as stacks, an unreadable slot empty.
fn slot_stacks<const N: usize>(host: &dyn Host, entity: BlockEntityRef) -> [Option<ItemStack>; N] {
    std::array::from_fn(|slot| {
        u32::try_from(slot)
            .ok()
            .and_then(|slot| entity.item_slot(host, slot).ok().flatten())
    })
}

/// One item of the held stack into an empty `slot`; None when the slot is
/// full or the hand cannot give. The hand and the slot change in one
/// transaction, so a refused write spends nothing.
fn insert_slot(
    host: &mut dyn ServerHost,
    entity: BlockEntityRef,
    slot: u32,
    click: &BlockClick<'_>,
    held: &ItemStack,
) -> Option<()> {
    if entity.item_slot(&*host, slot).ok().flatten().is_some() {
        return None;
    }
    let mut one = held.clone();
    one.set_count(1).ok()?;
    let place = ItemPlace::PlayerHand {
        player: click.player,
        hand: click.hand,
    };
    let resource = ItemResource::of(held);
    host.transaction(|host, tx| {
        if place.extract(host, tx, &resource, 1) == 0 {
            return Err(());
        }
        entity
            .set_item_slot(host, tx, slot, Some(one))
            .map_err(|_| ())?;
        entity.set_changed(host).map_err(|_| ())?;
        Ok::<(), ()>(())
    })
    .ok()?;
    Some(())
}

/// `AltarBlockEntity.activate`'s empty-hand branch: pop the highest filled
/// slot above the altar.
fn withdraw(
    host: &mut dyn ServerHost,
    level: LevelRef,
    entity: BlockEntityRef,
    pos: [i32; 3],
) -> Option<InteractionResult> {
    let stacks: [Option<ItemStack>; ALTAR_SLOTS] = slot_stacks(host, entity);
    let names = slot_ids(&*host, &stacks);
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    let slot = runtime::last_slot(&names)?;
    let stack = stacks[slot].clone()?;
    let at = [
        f64::from(pos[0]) + 0.5,
        f64::from(pos[1]) + 1.0,
        f64::from(pos[2]) + 0.5,
    ];
    level
        .spawn_item(host, at[0], at[1], at[2], stack, 10)
        .ok()?;
    let slot = u32::try_from(slot).ok()?;
    host.transaction(|host, tx| {
        entity.set_item_slot(host, tx, slot, None).map_err(|_| ())?;
        entity.set_changed(host).map_err(|_| ())?;
        Ok::<(), ()>(())
    })
    .ok()?;
    Some(InteractionResult::SuccessServer)
}

/// One brazier the altar reads.
struct Brazier {
    entity: BlockEntityRef,
    held: Option<ItemStack>,
}

/// `RitualPillars.getRecipeBraziers` / `RitualRegistry.getIncenses`: every
/// brazier in the 9x9 on the altar's level, with its stack.
fn braziers(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> Vec<Brazier> {
    let mut found = Vec::new();
    for dx in -INCENSE_RADIUS..=INCENSE_RADIUS {
        for dz in -INCENSE_RADIUS..=INCENSE_RADIUS {
            let at = [pos[0] + dx, pos[1], pos[2] + dz];
            if block_at(&*host, level, at) != BRAZIER {
                continue;
            }
            let Some(entity) = host.block_entity(level, at) else {
                continue;
            };
            let held = entity.item_slot(&*host, 0).ok().flatten();
            found.push(Brazier { entity, held });
        }
    }
    found
}

/// `RitualPillars.verifyPositionBlocks`: every stone of the ritual's level
/// stands where the pattern says.
fn pattern_ok(host: &dyn Host, level: LevelRef, pos: [i32; 3], ritual: &runtime::Ritual) -> bool {
    runtime::pillars(ritual.level).iter().all(|pillar| {
        let at = [
            pos[0] + pillar.offset[0],
            pos[1] + pillar.offset[1],
            pos[2] + pillar.offset[2],
        ];
        let wanted = match pillar.stone {
            runtime::PillarStone::Mundane => MUNDANE_STONE,
            runtime::PillarStone::Attuned => ATTUNED_STONE,
        };
        block_at(host, level, at) == wanted
    })
}

/// The sneak-empty-hand start: ingredients, stones and incense must all fit,
/// then the altar saves the ritual and the braziers lose their incense.
fn start_ritual(
    host: &mut dyn ServerHost,
    level: LevelRef,
    entity: BlockEntityRef,
    pos: [i32; 3],
    player: u128,
) -> InteractionResult {
    let stacks: [Option<ItemStack>; ALTAR_SLOTS] = slot_stacks(host, entity);
    let names = slot_ids(&*host, &stacks);
    let held: Vec<&str> = names
        .iter()
        .filter(|name| !name.is_empty())
        .map(String::as_str)
        .collect();
    let Some(ritual) = runtime::ritual_for(&held, in_tag) else {
        say(
            host,
            player,
            "No ritual found with these central ingredients",
        );
        return InteractionResult::Fail;
    };
    if !pattern_ok(&*host, level, pos, ritual) {
        say(
            host,
            player,
            "Ritual found but stones are not placed correctly",
        );
        return InteractionResult::Fail;
    }
    let found = braziers(host, level, pos);
    let held_ids: Vec<String> = found
        .iter()
        .filter_map(|brazier| brazier.held.as_ref().map(|stack| stack.item().id(&*host)))
        .collect();
    let incense_ids: Vec<&str> = runtime::incense_slots(held_ids.iter().map(String::as_str));
    if !runtime::incenses_match(&incense_ids, ritual, in_tag) {
        say(
            host,
            player,
            "Ritual found, but brazier ingredients are missing or not lit",
        );
        return InteractionResult::Fail;
    }
    let mut data = Compound::new();
    data.insert(ALTAR_PROGRESS.into(), Tag::Int(runtime::RITUAL_TICKS));
    data.insert(ALTAR_RITUAL.into(), Tag::String(ritual.id.into()));
    data.insert(
        ALTAR_INCENSES.into(),
        Tag::List(
            incense_ids
                .iter()
                .map(|id| Tag::String((*id).into()))
                .collect(),
        ),
    );
    if entity.merge_data(host, data).is_err() {
        return InteractionResult::Fail;
    }
    // `AltarBlockEntity.activate` lights every brazier in range and empties it:
    // the saved incenses are the only copy left afterwards.
    for brazier in &found {
        let mut lit = Compound::new();
        lit.insert(BRAZIER_BURNING.into(), Tag::Byte(1));
        let _ = brazier.entity.merge_data(host, lit);
    }
    let cleared = host.transaction(|host, tx| {
        for brazier in &found {
            brazier
                .entity
                .set_item_slot(host, tx, 0, None)
                .map_err(|_| ())?;
        }
        Ok::<(), ()>(())
    });
    if cleared.is_err() {
        return InteractionResult::Fail;
    }
    say(host, player, "Ritual started");
    InteractionResult::SuccessServer
}

/// Run a finished ritual's effect (`RitualEffect.doEffect`).
fn run_ritual(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    ritual: &runtime::Ritual,
    incenses: &[String],
) {
    match ritual.effect {
        runtime::Effect::Crafting => {
            if let runtime::Outcome::Item(id) = ritual.outcome {
                let at = [
                    f64::from(pos[0]) + 0.5,
                    f64::from(pos[1]) + 1.5,
                    f64::from(pos[2]) + 0.5,
                ];
                drop_resource(host, level, at, id);
            }
        }
        runtime::Effect::Summoning => {
            if let runtime::Outcome::Entity(kind) = ritual.outcome {
                let at = [
                    f64::from(pos[0]) + 0.5,
                    f64::from(pos[1]) + 2.0,
                    f64::from(pos[2]) + 0.5,
                ];
                let _ = host.summon(host.dimension(), kind, at, Compound::new());
            }
        }
        runtime::Effect::Grow => grow_ritual(host, level, pos),
        runtime::Effect::CauseRain | runtime::Effect::BanishRain => {
            if let Some(raining) = runtime::rain_target(ritual.effect) {
                let _ = level.set_weather(host, 0, RAIN_TICKS, raining, false);
            }
        }
        runtime::Effect::LifeDrain => life_drain(host, level, pos),
        runtime::Effect::Sacrifice => sacrifice(host, level, pos),
        runtime::Effect::TimeShift => {
            let incense_refs: Vec<&str> = incenses.iter().map(String::as_str).collect();
            if let Some((dimension, ticks)) = runtime::time_shift(&incense_refs) {
                // `RitualTimeShift.doEffect` shifts the day time, which is the
                // one clock every level shares: move it once, on the level
                // that owns it, whatever level the altar stands in.
                if let Some(clock) = host.level(dimension)
                    && let Some(now) = clock.clock_time(host)
                {
                    let _ = clock.set_clock_time(host, now + ticks);
                }
            }
        }
    }
}

/// Spawn one stack of `id` at `at`, if the item exists.
fn drop_resource(host: &mut dyn ServerHost, level: LevelRef, at: [f64; 3], id: &str) {
    let Ok(identifier) = Identifier::parse(id) else {
        return;
    };
    let Some(key) = host.item_key(&identifier) else {
        return;
    };
    let Some(stack) = ItemStack::new(key, 1) else {
        return;
    };
    let _ = level.spawn_item(host, at[0], at[1], at[2], stack, 10);
}

/// One draw from the level's random, written back so the stream advances.
fn roll(host: &mut dyn ServerHost, level: LevelRef, bound: i32) -> i32 {
    let Some(mut random) = level.random(host) else {
        return 0;
    };
    let value = random.next_int_bound(bound).unwrap_or(0);
    level.set_random(host, random);
    value
}

/// One draw in [0, 1) from the level's random, written back.
fn roll_unit(host: &mut dyn ServerHost, level: LevelRef) -> f64 {
    let Some(mut random) = level.random(host) else {
        return 1.0;
    };
    let value = random.next_double();
    level.set_random(host, random);
    value
}

/// `RitualGrow.doEffect`: bone meal over the 35x9x35 box, one position in 12.
/// Upstream checks `BonemealableBlock` before drawing; the port draws at every
/// position and lets `bone_meal` refuse (a block that cannot grow stays as it is).
fn grow_ritual(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) {
    for dx in -17..=17 {
        for dy in -4..=4 {
            for dz in -17..=17 {
                if roll(host, level, 12) != 0 {
                    continue;
                }
                let _ = level.bone_meal(host, [pos[0] + dx, pos[1] + dy, pos[2] + dz]);
            }
        }
    }
}

/// `RitualLifeDrain.doEffect`: monsters in the 45x17x45 box take 9 cactus
/// damage, and the total is split as healing over the players in the box.
fn life_drain(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) {
    let (min, max) = runtime::life_drain_box(pos);
    let found = level.entities_in(host, min, max).unwrap_or_default();
    let mut drained = 0.0_f32;
    for entity in found {
        let Some(kind) = entity.kind(host) else {
            continue;
        };
        if !host.entity_type_is_enemy(&kind.id(host)) {
            continue;
        }
        // The jar adds the full hit per monster whatever `hurt` answers; the
        // cactus call stays for the damage itself.
        let _ = entity.hurt(
            host,
            "minecraft:cactus",
            runtime::LIFE_DRAIN_HIT,
            None,
            None,
        );
        drained += runtime::LIFE_DRAIN_HIT;
    }
    let players: Vec<PlayerRef> = level
        .online_players(host)
        .unwrap_or_default()
        .into_iter()
        .filter(|player| {
            let at = player.entity().position(host);
            at.is_some_and(|at| inside(at, min, max))
        })
        .collect();
    let heal = runtime::life_drain_heal(drained, players.len());
    if heal <= 0.0 {
        return;
    }
    for player in players {
        let Some(living) = host.living(player.entity()) else {
            continue;
        };
        let _ = living.heal(host, heal);
    }
}

/// Whether a point is inside a box: the minimums included, the maximums
/// excluded, as `AABB.contains` reads.
fn inside(at: [f64; 3], min: [f64; 3], max: [f64; 3]) -> bool {
    (0..3).all(|axis| at[axis] >= min[axis] && at[axis] < max[axis])
}

/// `RitualSacrifice.doEffect`: living things in the 5x5x5 box lose 60 health
/// and one of the jar's nineteen drops spawns for each. Upstream damages the
/// box's first enemy once per enemy found (a bug); the port damages each one
/// once.
fn sacrifice(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) {
    let (min, max) = runtime::sacrifice_box(pos);
    let found = level.entities_in(host, min, max).unwrap_or_default();
    for entity in found {
        let Some(kind) = entity.kind(host) else {
            continue;
        };
        if kind.id(host) == "minecraft:player" {
            continue;
        }
        let Some(living) = host.living(entity) else {
            continue;
        };
        let health = living.health(host).unwrap_or(0.0);
        let _ = living.set_health(host, runtime::sacrifice_hit(health));
        let bound = i32::try_from(runtime::SACRIFICE_DROPS.len()).unwrap_or(1);
        let pick = usize::try_from(roll(host, level, bound)).unwrap_or(0);
        let id = runtime::SACRIFICE_DROPS[pick.min(runtime::SACRIFICE_DROPS.len() - 1)];
        let at = [
            f64::from(pos[0]) + 0.5,
            f64::from(pos[1]) + 1.5,
            f64::from(pos[2]) + 0.5,
        ];
        drop_resource(host, level, at, id);
    }
}

/// A standing stone's aura (`AcceleratorStandingStoneTile` and friends): the
/// effect on every living entity in the 21x21x21 box.
fn aura(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    effect: EffectKey,
    ticks: i32,
    amplifier: i32,
) {
    let min = [
        f64::from(pos[0]) - 10.0,
        f64::from(pos[1]) - 10.0,
        f64::from(pos[2]) - 10.0,
    ];
    let max = [
        f64::from(pos[0]) + 10.0,
        f64::from(pos[1]) + 10.0,
        f64::from(pos[2]) + 10.0,
    ];
    let found = level.entities_in(host, min, max).unwrap_or_default();
    for entity in found {
        let Some(living) = host.living(entity) else {
            continue;
        };
        let active = ActiveEffect::new(effect, ticks, amplifier, false, true, true);
        let _ = living.add_effect(host, &active);
    }
}

/// `GrowerStandingStoneTile.applyGrowthToArea`: the two layers under the stone,
/// radius 4, each position growing with a 3% chance. Upstream shuffles the list
/// first; each position is independent, so the order changes nothing.
fn grower(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) {
    for dx in -4..=4 {
        for dz in -4..=4 {
            for dy in [-1, -2] {
                if roll_unit(host, level) >= 0.03 {
                    continue;
                }
                let _ = grow_at(host, level, [pos[0] + dx, pos[1] + dy, pos[2] + dz]);
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Slice 12 - the staves, the mana and the imbuer.

/// The staff: the item a spell is cast from.
const STAFF: &str = "rootsclassic:staff";
/// The Imbuer block and its block entity type.
const IMBUER: &str = "rootsclassic:imbuer";
const IMBUER_TYPE: &str = "imbuer";
/// The Imbuer's saved progress, in its block entity's own compound.
const IMBUER_PROGRESS: &str = "progress";
/// The custom-data keys a staff (and the powder it is made from) carries:
/// the spell's four values and the remaining uses (`SpellData`, `StaffUses`).
const SPELL_KEY: &str = "rootsclassic:spell";
const STAFF_USES_KEY: &str = "rootsclassic:staff_uses";
/// The wooden-rod item tag the Imbuer's first slot accepts (`Tags.Items.RODS_WOODEN`).
const RODS_WOODEN: &str = "c:rods/wooden";
/// The damage type the spells use. The jar's own `rootsclassic:generic` damage type is
/// not carried; the vanilla magic type is the closest one the pin names.
const SPELL_DAMAGE: &str = "minecraft:magic";
/// The nether wart spell's damage type: the jar's `rootsclassic:fire`, carried
/// with its `is_fire`/`bypasses_armor` tag entries.
const NETHER_WART_DAMAGE: &str = "rootsclassic:fire";
/// The sunflower's fall-through damage type: the jar's `caster.damageSources().inFire()`.
const IN_FIRE_DAMAGE: &str = "minecraft:in_fire";
/// The vanilla block tag of the small flowers: `FlowerBlock`'s set at 26.3.
const SMALL_FLOWERS: &str = "minecraft:small_flowers";
// The blue orchid's soil tags: the jar tests `BlockTags.BASE_STONE_OVERWORLD`,
// `BlockTags.DIRT` and `BlockTags.SAND` (plus grass and gravel by block).
const BASE_STONE_OVERWORLD: &str = "minecraft:base_stone_overworld";
const DIRT_BLOCKS: &str = "minecraft:dirt";
const SAND_BLOCKS: &str = "minecraft:sand";

/// The keys the staff glue names, resolved once at registration.
struct StaffIds {
    staff: ItemKey,
    powder: ItemKey,
}

static STAFF_IDS: OnceLock<StaffIds> = OnceLock::new();

/// A player's mana (`ManaAttachment`): 40 of 40 by default, saved under
/// `horizon:attachments` / `rootsclassic` / `mana` with the jar's own keys.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Mana {
    mana: f32,
    max: f32,
}

fn mana_default() -> Mana {
    Mana {
        mana: runtime::MANA_MAX,
        max: runtime::MANA_MAX,
    }
}

/// `ManaAttachment.writeNBT`: `{mana, maxMana}` as floats.
fn encode_mana(mana: &Mana) -> Result<Compound, AttachmentError> {
    let mut out = Compound::new();
    out.insert("mana".into(), Tag::Float(mana.mana.to_bits()));
    out.insert("maxMana".into(), Tag::Float(mana.max.to_bits()));
    Ok(out)
}

/// `ManaAttachment.readNBT`: the saved floats, clamped as `setMana` clamps.
fn decode_mana(data: &Compound) -> Result<Mana, AttachmentError> {
    let max = float_of(data, "maxMana").unwrap_or(runtime::MANA_MAX);
    let mana = float_of(data, "mana").unwrap_or(max).clamp(0.0, max);
    Ok(Mana { mana, max })
}

/// The mana every player carries. `sync: false`: the mana bar is a client HUD
/// (`ManaBarEvent`) this slice does not draw, so nothing reads it on a client.
static MANA: AttachmentType<Mana> = AttachmentType {
    namespace: MOD_ID,
    name: "mana",
    default: mana_default,
    codec: Some(AttachmentCodec {
        encode: encode_mana,
        decode: decode_mana,
    }),
    copy_on_death: false,
    sync: false,
};

/// A float tag's value: `Tag::Float` holds its bit pattern.
fn float_of(data: &Compound, key: &str) -> Option<f32> {
    match tag_of(data, key) {
        Some(Tag::Float(bits)) => Some(f32::from_bits(*bits)),
        Some(Tag::Double(bits)) => Some(f64::from_bits(*bits) as f32),
        _ => None,
    }
}

/// The player's mana, or the default when nothing is stored yet.
fn mana_of(host: &mut dyn ServerHost, player: PlayerRef) -> Option<Mana> {
    MANA.get(host.attachments(), mod_api::Holder::Player(player.uuid()))
        .ok()
}

/// `player.setData(RootsAttachments.MANA, mana)`.
fn set_mana(host: &mut dyn ServerHost, player: PlayerRef, mana: Mana) {
    let holder = mod_api::Holder::Player(player.uuid());
    let _ = MANA.set(host.attachments(), holder, mana);
}

/// The `minecraft:custom_data` compound of a stack, if it carries one.
fn custom_data(stack: &ItemStack) -> Option<Compound> {
    let patch = stack.components()?;
    match tag_of(patch.as_nbt(), "minecraft:custom_data")? {
        Tag::Compound(custom) => Some(custom.clone()),
        _ => None,
    }
}

/// The spell a staff carries (`SpellData`), read from its custom data.
fn spell_of(stack: &ItemStack) -> Option<runtime::Spell> {
    let custom = custom_data(stack)?;
    let Tag::Compound(spell) = tag_of(&custom, SPELL_KEY)? else {
        return None;
    };
    Some(runtime::Spell {
        effect: read_string(spell, "effect"),
        potency: read_int(spell, "potency"),
        efficiency: read_int(spell, "efficiency"),
        size: read_int(spell, "size"),
    })
}

/// The remaining and maximum uses a staff carries (`StaffUses`).
fn staff_uses(stack: &ItemStack) -> Option<(i32, i32)> {
    let custom = custom_data(stack)?;
    let Tag::Compound(uses) = tag_of(&custom, STAFF_USES_KEY)? else {
        return None;
    };
    Some((read_int(uses, "uses"), read_int(uses, "max_uses")))
}

/// A staff stack carrying `spell` and `uses` (`StaffItem.createData`).
fn staff_stack(spell: &runtime::Spell, uses: i32) -> Option<ItemStack> {
    let ids = STAFF_IDS.get()?;
    let mut stack = ItemStack::new(ids.staff, 1)?;
    let mut custom = Compound::new();
    let mut data = Compound::new();
    data.insert("effect".into(), Tag::String(spell.effect.as_str().into()));
    data.insert("potency".into(), Tag::Int(spell.potency));
    data.insert("efficiency".into(), Tag::Int(spell.efficiency));
    data.insert("size".into(), Tag::Int(spell.size));
    custom.insert(SPELL_KEY.into(), Tag::Compound(data));
    let mut remaining = Compound::new();
    remaining.insert("uses".into(), Tag::Int(uses));
    remaining.insert("max_uses".into(), Tag::Int(uses));
    custom.insert(STAFF_USES_KEY.into(), Tag::Compound(remaining));
    let mut patch = Compound::new();
    patch.insert("minecraft:custom_data".into(), Tag::Compound(custom));
    stack.set_components(patch).ok()?;
    Some(stack)
}

/// Takes one use off the staff in the held slot, keeping its spell.
fn wear_staff(host: &mut dyn ServerHost, player: PlayerRef, uses: i32, max: i32) {
    let Some(slot) = player.selected_slot(&*host) else {
        return;
    };
    let Ok(slot) = i32::try_from(slot) else {
        return;
    };
    let place = ItemPlace::PlayerSlot {
        player: player.uuid(),
        slot,
    };
    let _ = host.transaction(|host, tx| {
        place.edit(host, tx, |stack| {
            let current = stack.components();
            let mut patch: Compound = match current {
                Some(components) => Compound::from(components),
                None => Compound::new(),
            };
            let mut custom = match remove_key(&mut patch, "minecraft:custom_data") {
                Some(Tag::Compound(custom)) => custom,
                _ => Compound::new(),
            };
            let mut remaining = Compound::new();
            remaining.insert("uses".into(), Tag::Int(uses));
            remaining.insert("max_uses".into(), Tag::Int(max));
            custom.insert(STAFF_USES_KEY.into(), Tag::Compound(remaining));
            patch.insert("minecraft:custom_data".into(), Tag::Compound(custom));
            let _ = stack.set_components(patch);
        });
        Ok::<(), ()>(())
    });
}

/// `StaffItem.releaseUsing` on the server: a staff held past the charge casts its
/// spell when the player's mana covers the cost, spending the mana and one use.
fn cast(host: &mut dyn ServerHost, stack: &ItemStack) {
    let Some(spell) = spell_of(stack) else {
        return;
    };
    let Some((uses, max)) = staff_uses(stack) else {
        return;
    };
    if uses <= 0 {
        return;
    }
    let Some(base) = runtime::spell_cost(&spell.effect) else {
        return;
    };
    let Some(player) = host.players().acting_player() else {
        return;
    };
    let Some(mut mana) = mana_of(host, player) else {
        return;
    };
    let cost = runtime::mana_cost(base, spell.efficiency);
    let Some(next) = runtime::spend(mana.mana, mana.max, cost) else {
        return;
    };
    mana.mana = next;
    set_mana(host, player, mana);
    wear_staff(host, player, uses - 1, max);
    cast_spell(host, player, &spell);
}

/// The staff's own effects this port carries: the allium, rose, nether wart,
/// apple, dandelion, chorus, peony, lilac, sunflower, white tulip, blue orchid,
/// pink tulip, lily pad and radiant daisy components. Every other component's
/// `doEffect` is a recorded gap.
fn cast_spell(host: &mut dyn ServerHost, player: PlayerRef, spell: &runtime::Spell) {
    if spell.effect == "rootsclassic:apple" {
        cast_apple(host, player, spell.potency);
        return;
    }
    let Some(level) = player.level(&*host) else {
        return;
    };
    let caster = player.entity();
    let Some(eye) = caster.eye_position(&*host) else {
        return;
    };
    let Some(rotation) = caster.rotation(&*host) else {
        return;
    };
    let look = look_vector(rotation[0], rotation[1]);
    if spell.effect == "rootsclassic:chorus" {
        // `ComponentChorus.doEffect`: only the caster is moved, to
        // `pos + look * (8 + 8 * potency)` (the jar's `setPos`; the pin's
        // `teleport_to` places the player and tells it, keeping its motion).
        if let Some(position) = caster.position(&*host) {
            let target = runtime::chorus_target(position, look, spell.potency);
            let _ = caster.teleport_to(host, target, None);
        }
        return;
    }
    if spell.effect == "rootsclassic:peony" {
        // `ComponentPeony.doEffect`: the flowers collected around the caster
        // halve into the heal (plus 2 per potency). The box is not the spell's.
        cast_peony(host, level, player, spell.potency);
        return;
    }
    if spell.effect == "rootsclassic:lilac" {
        // `ComponentLilac.doEffect`: the ray names a block and the five-block
        // cross around it is grown. The box is not the spell's.
        cast_lilac(host, level, player, spell.potency, spell.size);
        return;
    }
    if spell.effect == "rootsclassic:azure_bluet" {
        // `ComponentAzureBluet.doEffect`: the ray names a block, which the
        // cast's tier may destroy, then half of its neighbours. The box is not
        // the spell's.
        cast_azure_bluet(host, level, player, spell.potency, spell.size);
        return;
    }
    if spell.effect == "rootsclassic:blue_orchid" {
        // `ComponentBlueOrchid.doEffect`: the ray names a soil block, which
        // becomes dirt (grass) and is copied above it; the living targets in
        // its box are launched, and the ring around it is decorated.
        cast_blue_orchid(host, level, player, spell.potency, spell.size);
        return;
    }
    if spell.effect == "rootsclassic:lily_pad" {
        // `ComponentLilyPad.doEffect`: the ray names a block and the five
        // positions above it are watered where water may replace them. The
        // box is not the spell's.
        cast_lily_pad(host, level, player, spell.size);
        return;
    }
    if spell.effect == "rootsclassic:radiant_daisy" {
        // `ComponentRadiantDaisy.doEffect`: a stepped beam hurts and blinds
        // the first living target on its line. The box is not the spell's.
        cast_radiant_daisy(host, level, player, spell.potency, spell.size);
        return;
    }
    if spell.effect == "rootsclassic:poisonous_potato" {
        // `ComponentPoisonousPotato.doEffect`: the stepped ray names a block
        // and a real (not visual-only) lightning bolt strikes it.
        let reach = runtime::poisonous_potato_reach(spell.size);
        let pos = ray_target(&*host, level, eye, look, reach);
        let at = [f64::from(pos[0]), f64::from(pos[1]), f64::from(pos[2])];
        let _ = level.strike_lightning(host, at, false);
        return;
    }
    let point = runtime::cast_point(eye, look);
    let size = runtime::spell_size(spell.size);
    let (min, max) = runtime::spell_box(point, size);
    // The box's online players, for the dandelion: a player's motion is
    // client-owned, so it is sent to them rather than set on the entity.
    let players = if spell.effect == "rootsclassic:dandelion" {
        level.online_players(&*host).unwrap_or_default()
    } else {
        Vec::new()
    };
    let Some(found) = level.entities_in(&*host, min, max) else {
        return;
    };
    let disable_pvp = chances().disable_pvp();
    // The pink tulip heals its caster by the target count; the jar does it
    // inside the loop (N heals of N x (1 + 0.5 * potency)), so the port counts
    // and heals once after the loop (an upstream defect fixed).
    let mut pink_targets = 0usize;
    let mut pink_hits = 0usize;
    for target in found {
        if target.id() == caster.id() {
            continue;
        }
        if host.living(target).is_none() {
            continue;
        }
        match spell.effect.as_str() {
            "rootsclassic:allium" => {
                let amount = runtime::allium_damage(spell.potency);
                let _ = target.hurt(host, SPELL_DAMAGE, amount, None, Some(caster));
            }
            "rootsclassic:rose_bush" => {
                let amount = runtime::rose_damage(spell.potency);
                let _ = target.hurt(host, SPELL_DAMAGE, amount, None, Some(caster));
            }
            "rootsclassic:nether_wart" => {
                // `ComponentNetherWart.doEffect`: hurt, then ignite. A player
                // target is skipped only when `disablePVP` is on.
                let is_player = match target.kind(host) {
                    Some(kind) => kind.id(host) == "minecraft:player",
                    None => false,
                };
                if !runtime::pvp_targets(is_player, disable_pvp) {
                    continue;
                }
                let amount = runtime::nether_wart_damage(spell.potency);
                let _ = target.hurt(host, NETHER_WART_DAMAGE, amount, None, Some(caster));
                let ticks = runtime::nether_wart_fire_seconds(spell.potency) * 20;
                let _ = target.set_remaining_fire_ticks(host, ticks);
            }
            "rootsclassic:white_tulip" => {
                // `ComponentWhiteTulip.doEffect`: hurt and slow every living
                // target but the caster; a player target is skipped only when
                // `disablePVP` is on.
                let is_player = match target.kind(host) {
                    Some(kind) => kind.id(host) == "minecraft:player",
                    None => false,
                };
                if !runtime::pvp_targets(is_player, disable_pvp) {
                    continue;
                }
                let amount = runtime::white_tulip_damage(spell.potency);
                let _ = target.hurt(host, SPELL_DAMAGE, amount, None, Some(caster));
                let Some(living) = host.living(target) else {
                    continue;
                };
                let Some(key) = host.effect_key("minecraft:slowness") else {
                    continue;
                };
                let effect = ActiveEffect::new(
                    key,
                    runtime::white_tulip_slowness_ticks(spell.potency),
                    spell.potency,
                    false,
                    true,
                    true,
                );
                let _ = living.add_effect(host, &effect);
            }
            "rootsclassic:pink_tulip" => {
                // `ComponentPinkTulip.doEffect`: hurt every living target but
                // the caster, counting all of them for the caster's heal.
                pink_targets += 1;
                let is_player = match target.kind(host) {
                    Some(kind) => kind.id(host) == "minecraft:player",
                    None => false,
                };
                if !runtime::pvp_targets(is_player, disable_pvp) {
                    continue;
                }
                let amount = runtime::pink_tulip_damage(spell.potency);
                let _ = target.hurt(host, SPELL_DAMAGE, amount, None, Some(caster));
                pink_hits += 1;
            }
            "rootsclassic:sunflower" => {
                // `ComponentSunflower.doEffect`: an undead target takes its own
                // fire hit, burns and is weakened and slowed; every other
                // target takes a plain in-fire hit. The jar's running total
                // across the targets and its second hit on the undead are not
                // reproduced (an upstream defect fixed).
                let is_player = match target.kind(host) {
                    Some(kind) => kind.id(host) == "minecraft:player",
                    None => false,
                };
                if !runtime::pvp_targets(is_player, disable_pvp) {
                    continue;
                }
                let undead = match target.kind(host) {
                    Some(kind) => host.entity_type_in_tag(&kind.id(host), "minecraft:undead"),
                    None => false,
                };
                if undead {
                    let amount = runtime::sunflower_damage(spell.potency, true);
                    let _ = target.hurt(host, NETHER_WART_DAMAGE, amount, None, Some(caster));
                    let ticks = runtime::sunflower_fire_seconds(spell.potency) * 20;
                    let _ = target.set_remaining_fire_ticks(host, ticks);
                    let Some(living) = host.living(target) else {
                        continue;
                    };
                    let amplifier = runtime::sunflower_amplifier(spell.potency);
                    for id in ["minecraft:weakness", "minecraft:slowness"] {
                        let Some(key) = host.effect_key(id) else {
                            continue;
                        };
                        let effect = ActiveEffect::new(
                            key,
                            runtime::SUNFLOWER_POTION_DURATION,
                            amplifier,
                            false,
                            true,
                            true,
                        );
                        let _ = living.add_effect(host, &effect);
                    }
                } else {
                    let amount = runtime::sunflower_damage(spell.potency, false);
                    let _ = target.hurt(host, IN_FIRE_DAMAGE, amount, None, Some(caster));
                }
            }
            "rootsclassic:dandelion" => {
                // `ComponentDandelion.doEffect`: every living target but the
                // caster is launched along the caster's look. A mob's motion is
                // set directly; for a player the jar sets `hurtMarked`, which
                // the pin expresses as `PlayerRef::set_velocity` (the motion
                // packet) because `EntityRef::set_velocity` refuses players.
                let velocity = runtime::dandelion_velocity(look, spell.potency);
                if let Some(player) = players.iter().find(|p| p.entity().id() == target.id()) {
                    let _ = player.set_velocity(host, velocity);
                } else {
                    let _ = target.set_velocity(host, velocity);
                }
            }
            _ => {}
        }
    }
    // The pink tulip's heal, once by the jar's own amount (every living target
    // in the box), and only when a target took the spell: the jar heals inside
    // the loop, so it heals nothing when every target was skipped.
    if pink_hits == 0 {
        return;
    }
    if let Some(living) = host.living(caster) {
        let _ = living.heal(host, runtime::pink_tulip_heal(pink_targets, spell.potency));
    }
}

/// `ComponentApple.doEffect` on the server: the caster's effects are cleared
/// and every bad one comes back as its good counterpart, keeping the jar's
/// duration and raising the amplifier by the spell's potency.
fn cast_apple(host: &mut dyn ServerHost, caster: PlayerRef, potency: i32) {
    let Some(living) = host.living(caster.entity()) else {
        return;
    };
    let Some(active) = living.effects(&*host) else {
        return;
    };
    living.remove_all_effects(host);
    for effect in active {
        let id = effect.id.id(&*host);
        let Some((good, amplifier)) = runtime::apple_effect(&id, effect.amplifier, potency) else {
            continue;
        };
        let Some(key) = host.effect_key(good) else {
            continue;
        };
        // `new MobEffectInstance(good, effect.getDuration(), amplifier + potency)`:
        // vanilla's default flags are not ambient, visible, icon shown.
        let swapped = ActiveEffect::new(key, effect.duration, amplifier, false, true, true);
        let _ = living.add_effect(host, &swapped);
    }
}

/// `ComponentPeony`: every flower, tall flower and double plant in the 10x10x3
/// box around the caster is collected, and the caster is healed by
/// `collected / 2 + 2 * potency`.
///
/// The jar runs its collection every tick the staff is held (and keeps the
/// list on the shared component instance), so a longer hold heals more and
/// another player's list can leak in; this port collects the box once, at the
/// cast, which is the behaviour the heal means. Recorded in `notes.md`.
fn cast_peony(host: &mut dyn ServerHost, level: LevelRef, caster: PlayerRef, potency: i32) {
    let target = caster.entity();
    let Some(position) = target.position(&*host) else {
        return;
    };
    let origin = [
        position[0].floor() as i32,
        position[1].floor() as i32,
        position[2].floor() as i32,
    ];
    let (min, max) = runtime::peony_box(origin);
    let mut collected = 0usize;
    for x in min[0]..=max[0] {
        for y in min[1]..=max[1] {
            for z in min[2]..=max[2] {
                let Some(block) = level.block(&*host, [x, y, z]) else {
                    continue;
                };
                let small = host.block_in_tag(block, SMALL_FLOWERS).unwrap_or(false);
                if runtime::peony_counts(&block.id(&*host), small) {
                    collected += 1;
                }
            }
        }
    }
    let Some(living) = host.living(target) else {
        return;
    };
    let _ = living.heal(host, runtime::peony_heal(collected, potency));
}

/// `ComponentLilac.doEffect`: the stepped ray names a block, then the block and
/// its east/west/north/south neighbours are each grown.
///
/// The jar writes the five calls as one `&&` chain, so the first block that
/// does not grow stops the rest - although every call has side effects and the
/// chain's value is never read (its advancement code is commented out). The
/// port tries all five; recorded under the fixed upstream defects.
fn cast_lilac(
    host: &mut dyn ServerHost,
    level: LevelRef,
    caster: PlayerRef,
    potency: i32,
    size: i32,
) {
    let target = caster.entity();
    let Some(eye) = target.eye_position(&*host) else {
        return;
    };
    let Some(rotation) = target.rotation(&*host) else {
        return;
    };
    let look = look_vector(rotation[0], rotation[1]);
    let pos = ray_target(&*host, level, eye, look, runtime::lilac_reach(size));
    let _ = grow_block_safe(host, level, pos, potency);
    for [dx, dz] in [[1, 0], [-1, 0], [0, -1], [0, 1]] {
        let _ = grow_block_safe(host, level, [pos[0] + dx, pos[1], pos[2] + dz], potency);
    }
}

/// `ComponentLilac.growBlockSafe`: on a `nextInt(5 - potency) < 2` roll, a
/// nether wart below age 3 gains one age (a clients-only block write, the jar's
/// flag 2) or a bonemealable block is bone-mealed. Whether something grew.
fn grow_block_safe(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    potency: i32,
) -> bool {
    let Some(state) = level.block_state(&*host, pos) else {
        return false;
    };
    let Some(text) = host.block_state_string(state) else {
        return false;
    };
    let (name, age) = split_state(&text);
    // The jar draws only for a bonemealable block or a wart; the port draws
    // once per block and lets `bone_meal` refuse a block that cannot grow (the
    // grow ritual's recorded deviation).
    let roll = roll(host, level, runtime::lilac_bound(potency));
    if !runtime::lilac_grows(roll) {
        return false;
    }
    if name == "minecraft:nether_wart" {
        let Some(age) = age else {
            return false;
        };
        if age >= 3 {
            return false;
        }
        // `setBlock(pos, state.setValue(AGE, age + 1), 2)`: flag 2 is clients only.
        let grown = format!("minecraft:nether_wart[age={}]", age + 1);
        let Some(state) = host.block_state_id(&grown) else {
            return false;
        };
        return matches!(
            level.set_block(host, pos, state, BlockUpdateFlags::CLIENTS),
            Ok(true)
        );
    }
    level.bone_meal(host, pos)
}

/// `ComponentAzureBluet.doEffect`: the stepped ray names a block, which is
/// destroyed when the cast's tier can drop it, and then each of its six
/// neighbours on its own 50% draw.
fn cast_azure_bluet(
    host: &mut dyn ServerHost,
    level: LevelRef,
    caster: PlayerRef,
    potency: i32,
    size: i32,
) {
    let target = caster.entity();
    let Some(eye) = target.eye_position(&*host) else {
        return;
    };
    let Some(rotation) = target.rotation(&*host) else {
        return;
    };
    let look = look_vector(rotation[0], rotation[1]);
    let pos = ray_target(&*host, level, eye, look, runtime::azure_reach(size));
    let _ = destroy_block_safe(host, level, pos, potency);
    for offset in runtime::AZURE_NEIGHBOURS {
        if !draw_boolean(host, level) {
            continue;
        }
        let neighbour = [pos[0] + offset[0], pos[1] + offset[1], pos[2] + offset[2]];
        let _ = destroy_block_safe(host, level, neighbour, potency);
    }
}

/// `ComponentAzureBluet.destroyBlockSafe`: destroy `pos` when the tier
/// `2 + potency` may drop it (it is not in that tier's "incorrect" tag) and its
/// destroy speed is not -1 (bedrock), dropping its resources. Whether it broke.
fn destroy_block_safe(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    potency: i32,
) -> bool {
    let Some(state) = level.block_state(&*host, pos) else {
        return false;
    };
    let Some(block) = level.block(&*host, pos) else {
        return false;
    };
    let tier = runtime::azure_tier(potency);
    // An unavailable tag read never destroys (the conservative reading).
    let incorrect = host
        .block_in_tag(block, tier.incorrect_tag())
        .unwrap_or(true);
    let speed = host.block_states().destroy_speed(state);
    if !runtime::azure_destroys(incorrect, speed) {
        return false;
    }
    matches!(
        level.destroy_block(host, pos, true, None, false),
        Ok(Some(_))
    )
}

/// One `nextBoolean()` from the level's random, written back so the stream
/// advances.
fn draw_boolean(host: &mut dyn ServerHost, level: LevelRef) -> bool {
    let Some(mut random) = level.random(host) else {
        return false;
    };
    let value = random.next_boolean();
    level.set_random(host, random);
    value
}

/// `ComponentBlueOrchid.doEffect`: the aimed block, when it is one of the jar's
/// soil families, becomes dirt (a grass block) and is copied above itself,
/// every living target in `pos +/- size` but the caster is launched to
/// `0.65 + nextDouble() + 0.25 * potency`, and the decoration ring around the
/// block follows the jar's own draws.
fn cast_blue_orchid(
    host: &mut dyn ServerHost,
    level: LevelRef,
    caster: PlayerRef,
    potency: i32,
    size: i32,
) {
    let target = caster.entity();
    let Some(eye) = target.eye_position(&*host) else {
        return;
    };
    let Some(rotation) = target.rotation(&*host) else {
        return;
    };
    let look = look_vector(rotation[0], rotation[1]);
    // The jar's `size` parameter is `SIZE_BASE + SIZE_PER_LEVEL * size`.
    let half = runtime::spell_size(size);
    let reach = runtime::blue_orchid_reach(half as i32);
    let pos = ray_target(&*host, level, eye, look, reach);
    let Some(state) = level.block_state(&*host, pos) else {
        return;
    };
    let Some(text) = host.block_state_string(state) else {
        return;
    };
    let name = split_state(&text).0;
    let Some(block) = level.block(&*host, pos) else {
        return;
    };
    // An unavailable tag read never counts as soil (the conservative reading,
    // as the azure bluet's tier read).
    let base_stone = host
        .block_in_tag(block, BASE_STONE_OVERWORLD)
        .unwrap_or(false);
    let dirt = host.block_in_tag(block, DIRT_BLOCKS).unwrap_or(false);
    let sand = host.block_in_tag(block, SAND_BLOCKS).unwrap_or(false);
    if !runtime::blue_orchid_soil(name, base_stone, dirt, sand) {
        return;
    }
    let mut state = state;
    if name == "minecraft:grass_block" {
        let Some(dirt) = host.block_state_id("minecraft:dirt") else {
            return;
        };
        state = dirt;
        let _ = level.set_block(host, pos, state, update_all());
    }
    let above = [pos[0], pos[1] + 1, pos[2]];
    let _ = level.set_block(host, above, state, update_all());
    let at = |axis: usize| f64::from(pos[axis]);
    let min = [at(0) - half, at(1) - half, at(2) - half];
    let max = [at(0) + half, at(1) + half, at(2) + half];
    // A player's motion is client-owned: it takes the motion packet instead.
    let players = level.online_players(&*host).unwrap_or_default();
    let found = level.entities_in(&*host, min, max).unwrap_or_default();
    for entity in found {
        if entity.id() == target.id() || host.living(entity).is_none() {
            continue;
        }
        let lift = runtime::blue_orchid_lift(potency, roll_unit(host, level));
        let old = entity.velocity(&*host).unwrap_or([0.0, 0.0, 0.0]);
        let velocity = [old[0], lift, old[2]];
        if let Some(player) = players.iter().find(|p| p.entity().id() == entity.id()) {
            let _ = player.set_velocity(host, velocity);
        } else {
            let _ = entity.set_velocity(host, velocity);
        }
    }
    for ([dx, dy, dz], bound) in runtime::BLUE_ORCHID_DECOR {
        let place = match bound {
            Some(bound) => roll(host, level, bound) == 0,
            None => true,
        };
        if place {
            let spot = [pos[0] + dx, pos[1] + dy, pos[2] + dz];
            let _ = level.set_block(host, spot, state, update_all());
        }
    }
}

/// `ComponentLilyPad.doEffect`: the aimed block's above position and its four
/// horizontal neighbours become `water[level=15]` wherever the block there can
/// be replaced by water.
fn cast_lily_pad(host: &mut dyn ServerHost, level: LevelRef, caster: PlayerRef, size: i32) {
    let target = caster.entity();
    let Some(eye) = target.eye_position(&*host) else {
        return;
    };
    let Some(rotation) = target.rotation(&*host) else {
        return;
    };
    let look = look_vector(rotation[0], rotation[1]);
    // The jar's `size` parameter is `SIZE_BASE + SIZE_PER_LEVEL * size`.
    let half = runtime::spell_size(size);
    let reach = runtime::lily_pad_reach(half as i32);
    let pos = ray_target(&*host, level, eye, look, reach);
    let Some(water) = host.block_state_id(runtime::LILY_PAD_WATER) else {
        return;
    };
    for offset in runtime::LILY_PAD_OFFSETS {
        let spot = [pos[0] + offset[0], pos[1] + offset[1], pos[2] + offset[2]];
        let Some(state) = level.block_state(&*host, spot) else {
            continue;
        };
        let replaceable = host.block_states().replaceable(state);
        if !runtime::lily_pad_replaces(replaceable) {
            continue;
        }
        let _ = level.set_block(host, spot, water, update_all());
    }
}

/// `BlockState.canOcclude()` as the pin answers it: `BlockStates::is_solid_render`
/// (an opaque full cube) is the closest read - the pin exposes no `canOcclude`.
/// `None` is an unavailable read, which never bounces the beam.
fn occlusion(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> Option<bool> {
    let state = level.block_state(host, pos)?;
    host.block_states().is_solid_render(state)
}

/// Whether the block at `pos` is definitely free (`canOcclude()` false): only a
/// definite answer flips a beam axis, never an unavailable one.
fn free(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> bool {
    occlusion(host, level, pos) == Some(false)
}

/// `ComponentRadiantDaisy.doEffect` on the server: a beam of
/// `200 + 100 * size` steps of `look * 0.25`, from half a block ahead of the
/// caster at 1.5 above its feet, hurts the first living entity it meets in a
/// 0.5 box for `12 + 3 * (potency + bounce)` and blinds it
/// `40 + 20 * (potency + bounce)`; an occluding block bounces it, one axis at
/// a time, at 0.5 potency per bounce.
fn cast_radiant_daisy(
    host: &mut dyn ServerHost,
    level: LevelRef,
    caster: PlayerRef,
    potency: i32,
    size: i32,
) {
    let caster = caster.entity();
    let Some(position) = caster.position(&*host) else {
        return;
    };
    let Some(rotation) = caster.rotation(&*host) else {
        return;
    };
    let look = look_vector(rotation[0], rotation[1]);
    let mut pos = runtime::radiant_start(position, look);
    let mut motion = runtime::radiant_motion(look);
    let mut bounce = 0.0f64;
    let disable_pvp = chances().disable_pvp();
    for _ in 0..runtime::radiant_steps(size) {
        for axis in 0..3 {
            pos[axis] += motion[axis];
        }
        let (min, max) = runtime::radiant_box(pos);
        let found = level.entities_in(&*host, min, max).unwrap_or_default();
        let mut did_hit = false;
        for entity in found {
            if entity.id() == caster.id() || host.living(entity).is_none() {
                continue;
            }
            let is_player = match entity.kind(host) {
                Some(kind) => kind.id(host) == "minecraft:player",
                None => false,
            };
            // A player target is skipped only when `disablePVP` is on; the
            // beam goes on to the next target in the box.
            if !runtime::pvp_targets(is_player, disable_pvp) {
                continue;
            }
            did_hit = true;
            let amount = runtime::radiant_damage(potency, bounce);
            let _ = entity.hurt(host, SPELL_DAMAGE, amount, None, Some(caster));
            if let Some(key) = host.effect_key("minecraft:blindness") {
                let effect = ActiveEffect::new(
                    key,
                    runtime::radiant_blindness(potency, bounce),
                    0,
                    false,
                    true,
                    true,
                );
                if let Some(living) = host.living(entity) {
                    let _ = living.add_effect(host, &effect);
                }
            }
            // The jar's target loop ends at the first hit.
            break;
        }
        if did_hit {
            return;
        }
        let at = [
            pos[0].floor() as i32,
            pos[1].floor() as i32,
            pos[2].floor() as i32,
        ];
        if occlusion(&*host, level, at) != Some(true) {
            continue;
        }
        let Some(next) = runtime::radiant_bounce(potency, bounce) else {
            return;
        };
        bounce = next;
        let xp = free(&*host, level, [at[0] + 1, at[1], at[2]]);
        let xm = free(&*host, level, [at[0] - 1, at[1], at[2]]);
        motion[0] = runtime::radiant_axis(motion[0], !xp, !xm);
        let yp = free(&*host, level, [at[0], at[1] + 1, at[2]]);
        let ym = free(&*host, level, [at[0], at[1] - 1, at[2]]);
        motion[1] = runtime::radiant_axis(motion[1], !yp, !ym);
        let zp = free(&*host, level, [at[0], at[1], at[2] + 1]);
        let zm = free(&*host, level, [at[0], at[1], at[2] - 1]);
        motion[2] = runtime::radiant_axis(motion[2], !zp, !zm);
    }
}

/// The staff's `ItemPart`: the jar's `StaffItem` use, its uses and its break.
struct Staff;

#[mod_api::horizon_part]
impl ItemPart for Staff {
    /// `StaffItem.getUseDuration`: a staff is held like a bow.
    fn use_duration(&self, _: &dyn Host, event: &mut UseDurationEvent<'_>) {
        event.duration = runtime::STAFF_USE_DURATION;
    }

    /// `StaffItem.releaseUsing`: only a click held past the charge casts.
    fn release_using(&self, host: HostSide<'_>, event: &mut ReleaseUsingEvent<'_>) {
        let HostSide::Server(host) = host else {
            return;
        };
        if event.time_left >= runtime::STAFF_USE_DURATION - runtime::STAFF_CHARGE_TICKS {
            return;
        }
        cast(host, event.stack);
    }

    /// `StaffItem.inventoryTick`: a staff with no uses left breaks.
    fn inventory_tick(&self, host: &mut dyn ServerHost, event: &mut InventoryTickEvent<'_>) {
        let Some((uses, _)) = staff_uses(event.stack) else {
            return;
        };
        if uses > 0 {
            return;
        }
        let Some(player) = host.players().acting_player() else {
            return;
        };
        let place = ItemPlace::PlayerSlot {
            player: player.uuid(),
            slot: event.slot,
        };
        let resource = ItemResource::of(event.stack);
        let _ = host.transaction(|host, tx| {
            place.extract(host, tx, &resource, 1);
            Ok::<(), ()>(())
        });
    }
}

/// The living tools' shared `ItemPart`: the jar's `Living*Item.inventoryTick`
/// self-repair.
struct LivingTool;

#[mod_api::horizon_part]
impl ItemPart for LivingTool {
    /// `Living*Item.inventoryTick` → `RootsUtil.randomlyRepair(level.random, stack)`:
    /// a damaged stack has a 1-in-80 chance per tick to lose one damage point.
    fn inventory_tick(&self, host: &mut dyn ServerHost, event: &mut InventoryTickEvent<'_>) {
        let damage = event.stack.damage();
        if damage == 0 {
            return;
        }
        let Some(player) = host.players().acting_player() else {
            return;
        };
        let Some(level) = player.level(&*host) else {
            return;
        };
        let odds = runtime::LIVING_REPAIR_ODDS;
        let draw = level.with_random(host, |random| random.next_int_bound(odds));
        let Some(Ok(roll)) = draw else {
            return;
        };
        let Some(repaired) = runtime::living_repair(damage, roll) else {
            return;
        };
        let place = ItemPlace::PlayerSlot {
            player: player.uuid(),
            slot: event.slot,
        };
        let _ = host.transaction(|host, tx| {
            place.edit(host, tx, |stack| stack.set_damage(repaired));
            Ok::<(), ()>(())
        });
    }
}

/// The Imbuer's clicks: the rod and the powder go in, an empty hand takes them back.
struct ImbuerClick;
#[mod_api::horizon_part]
impl BlockPart for ImbuerClick {
    /// `ImbuerBlockEntity.activate` with an item: a wooden rod goes to the first
    /// slot, a spell powder to the second, one item at a time.
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        let level = host.level(host.dimension())?;
        if block_at(&*host, level, click.pos) != IMBUER {
            return None;
        }
        let entity = host.block_entity(level, click.pos)?;
        let held = click.stack?;
        let ids = STAFF_IDS.get()?;
        let slot = if item_in_tag(&*host, held.item(), RODS_WOODEN) {
            0
        } else if held.item() == ids.powder {
            1
        } else {
            return Some(InteractionResult::Pass);
        };
        if entity.item_slot(&*host, slot).ok().flatten().is_some() {
            return Some(InteractionResult::Pass);
        }
        match insert_into(host, entity, slot, click, held) {
            Some(()) => Some(InteractionResult::SuccessServer),
            None => Some(InteractionResult::Pass),
        }
    }

    /// The empty-hand click: while nothing is in progress the rod (first) or the
    /// powder is popped out of its slot.
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        if click.stack.is_some() {
            return Some(InteractionResult::Pass);
        }
        let level = host.level(host.dimension())?;
        if block_at(&*host, level, click.pos) != IMBUER {
            return None;
        }
        let entity = host.block_entity(level, click.pos)?;
        if read_int(&block_data(host, entity), IMBUER_PROGRESS) != 0 {
            return Some(InteractionResult::Pass);
        }
        for index in 0..runtime::IMBUER_SLOTS {
            let Ok(slot) = u32::try_from(index) else {
                continue;
            };
            let Some(stack) = entity.item_slot(&*host, slot).ok().flatten() else {
                continue;
            };
            level.pop_resource(host, click.pos, stack).ok()?;
            host.transaction(|host, tx| {
                entity.set_item_slot(host, tx, slot, None).map_err(|_| ())?;
                entity.set_changed(host).map_err(|_| ())?;
                Ok::<(), ()>(())
            })
            .ok()?;
            return Some(InteractionResult::SuccessServer);
        }
        Some(InteractionResult::Pass)
    }
}

/// One item of the held stack into `slot`, if the hand has it.
fn insert_into(
    host: &mut dyn ServerHost,
    entity: BlockEntityRef,
    slot: u32,
    click: &BlockClick<'_>,
    held: &ItemStack,
) -> Option<()> {
    let mut one = held.clone();
    one.set_count(1).ok()?;
    let place = ItemPlace::PlayerHand {
        player: click.player,
        hand: click.hand,
    };
    let resource = ItemResource::of(held);
    host.transaction(|host, tx| {
        if place.extract(host, tx, &resource, 1) == 0 {
            return Err(());
        }
        entity
            .set_item_slot(host, tx, slot, Some(one))
            .map_err(|_| ())?;
        entity.set_changed(host).map_err(|_| ())?;
        Ok::<(), ()>(())
    })
    .ok()?;
    Some(())
}

/// The Imbuer's block entity: two slots and a progress that turns them into a staff.
struct ImbuerEntity;

#[mod_api::horizon_part]
impl BlockPart for ImbuerEntity {}

#[mod_api::horizon_part]
impl BlockEntityPart for ImbuerEntity {
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }

    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// `ImbuerBlockEntity.serverTick`: with a rod and a powder in the slots the
    /// progress rises, and past 40 ticks the powder's spell becomes a staff.
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let progress = u32::try_from(read_int(&event.entity.nbt, IMBUER_PROGRESS)).unwrap_or(0);
        let rod = event.entity.items.first().and_then(|slot| slot.as_ref());
        let powder = event.entity.items.get(1).and_then(|slot| slot.as_ref());
        let (next, crafted) = runtime::imbue(progress, rod.is_some(), powder.is_some());
        if next != progress {
            write_int(
                &mut event.entity.nbt,
                IMBUER_PROGRESS,
                i32::try_from(next).unwrap_or(0),
            );
        }
        if !crafted {
            return;
        }
        let Some(powder) = event.entity.items.get(1).cloned().flatten() else {
            return;
        };
        let Some(spell) = spell_of(&powder) else {
            return;
        };
        let chances = chances();
        let uses = runtime::staff_uses(
            chances.staff_uses_basic(),
            chances.staff_uses_efficiency(),
            spell.efficiency,
        );
        let Some(staff) = staff_stack(&spell, uses) else {
            return;
        };
        let Some(level) = level_in_place(host) else {
            return;
        };
        if level.pop_resource(host, event.pos, staff).is_err() {
            return;
        }
        event.entity.items.fill(None);
    }
}

/// Whether `item` is in the merged item tag `tag` (`Tags::is_in_tag`).
fn item_in_tag(host: &dyn Host, item: ItemKey, tag: &str) -> bool {
    let Some(key) = Identifier::parse(tag)
        .ok()
        .and_then(|id| host.tags().key(&id))
    else {
        return false;
    };
    host.tags().is_in_tag(item, key).unwrap_or(false)
}
