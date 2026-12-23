#!/usr/bin/env python3
"""Carry the herbs-and-forage slice of Roots Classic 1.21.1-1.5.10 into the package root.

Since the SDK format (2026-11-18) the package is one flat `.hmod`: the carried content
lives at `assets/` and `data/` beside `src/` and the single `horizon-mod.toml`, not in a
second `content/` package.

The jar is the ATM10 one, kept at
`ports/_shared/carry-work/rootsclassic/RootsClassic-1.21.1-1.5.10.jar` (SHA-1
pinned below). Asset bytes are copied verbatim; the data files 26.3 spells
differently (item definitions, loot tables, recipes, tags) are written from the
jar's own values, and the block/item declarations name vanilla templates.

Run: python3 tools/carry_content.py [--jar PATH] [--check]
  --check  compare the files on disk with what the carry would write, exit 1
           on a difference (no writes).
"""
from __future__ import annotations

import argparse
import hashlib
import json
from pathlib import Path
import sys
import zipfile

ROOT = Path(__file__).resolve().parents[1]
DEFAULT_JAR = (
    ROOT.parent / "_shared/carry-work/rootsclassic" / "RootsClassic-1.21.1-1.5.10.jar"
)
JAR_SHA1 = "7d02ec46e4d276ebf556cdd529a75108b4724efd"
MOD = "rootsclassic"
# The version the registry entry and the artifacts carry is the port's own
# (`AGENT_PLAYBOOK.md` §1.7), not the upstream mod's, and it lives in `horizon-mod.toml`
# now (the only manifest); the jar's number stays in the provenance comments and the notes.
UPSTREAM_VERSION = "1.21.1-1.5.10"

HERBS = ["flare_orchid", "midnight_bloom", "radiant_daisy"]
BERRIES = ["blackcurrant", "redcurrant", "whitecurrant", "elderberry", "nightshade"]
MATERIALS = ["old_root", "verdant_sprig", "infernal_bulb", "dragons_eye"]
FOODS = ["rooty_stew", "fruit_salad", "healing_poultice"]
TOOLS = ["pestle"]
# Slice 2's powder chain: the mutating powder is made from growth powder.
POWDERS = ["growth_powder", "mutating_powder"]
# Slice 3's bark knife and the six barks it peels (DruidKnifeItem's bark map).
BARKS = ["oak_bark", "spruce_bark", "birch_bark", "jungle_bark", "acacia_bark", "dark_oak_bark"]
KNIFE = ["bark_knife"]
# Slice 4's spell powder: the mortar's product (the mortar itself is a block).
SPELLS = ["spell_powder"]
# Slice 12's staff: the item a spell is cast from.
STAVES = ["staff"]
# Slice 26's living tools: the self-repairing tools (one ItemPart on each).
LIVING = ["living_axe", "living_hoe", "living_pickaxe", "living_shovel", "living_sword"]
ITEMS = BERRIES + MATERIALS + FOODS + TOOLS + POWDERS + BARKS + KNIFE + SPELLS + STAVES + LIVING

# Slice 4's mortar block: an eight-slot station with its own block entity.
MORTAR = "mortar"

# Slice 5: the altar, the brazier and the ten standing stones. The stones are
# the ritual patterns' pillars; eight of them carry a ticking block entity.
ALTAR = "altar"
BRAZIER = "brazier"
# Slice 12: the staff-imbuing station (two slots and a block entity).
IMBUER = "imbuer"
STONES = [
    "accelerator_standing_stone",
    "aesthetic_standing_stone",
    "attuned_standing_stone",
    "entangler_standing_stone",
    "grower_standing_stone",
    "healer_standing_stone",
    "igniter_standing_stone",
    "mundane_standing_stone",
    "repulsor_standing_stone",
    "vacuum_standing_stone",
]
# The stones with a block entity in the jar (RootsRegistry *_TILE). Mundane and
# attuned are plain blocks.
TICKING_STONES = [name for name in STONES if name not in
                  ("mundane_standing_stone", "attuned_standing_stone")]
STATION_BLOCKS = [ALTAR, BRAZIER, IMBUER] + STONES

# Bytes copied unchanged from the jar (the mod's own MIT assets).
VERBATIM = (
    [f"assets/{MOD}/blockstates/{name}.json" for name in HERBS]
    + [f"assets/{MOD}/models/block/{name}.json" for name in HERBS]
    + [f"assets/{MOD}/models/item/{name}.json" for name in HERBS + ITEMS
       if name != "staff"]
    + [f"assets/{MOD}/textures/block/{name}.png" for name in HERBS]
    + [f"assets/{MOD}/textures/item/{name}.png" for name in ITEMS
       if name != "staff"]
    # Slice 12: the staff's own models and its three textures (it has no
    # `staff.png`: the base plus two glow layers).
    + [f"assets/{MOD}/models/item/staff.json",
       f"assets/{MOD}/models/item/staff_0.json",
       f"assets/{MOD}/models/item/staff_1.json",
       f"assets/{MOD}/textures/item/staff_base.png",
       f"assets/{MOD}/textures/item/staff_glow1.png",
       f"assets/{MOD}/textures/item/staff_glow2.png"]
    # The jar's own item tags, needed by the leaf roll (a random entry of it)
    # and by the barks the knife drops.
    + [f"data/{MOD}/tags/item/berries.json", f"data/{MOD}/tags/item/barks.json"]
    + [f"data/{MOD}/tags/item/barks/{species}.json" for species in
       ["acacia", "birch", "dark_oak", "jungle", "oak", "spruce"]]
    # Slice 14: the jar's fire damage type, which the nether wart spell uses.
    # Its two vanilla tag entries are written by TAGS below (this port carries
    # only `fire` of the jar's four types).
    + [f"data/{MOD}/damage_type/fire.json"]
    # Slice 4: the mortar's own blockstate, models and textures (the block
    # model is the jar's MrCrayfish one; the item model is separate).
    + [f"assets/{MOD}/blockstates/{MORTAR}.json",
       f"assets/{MOD}/models/block/{MORTAR}.json",
       f"assets/{MOD}/models/item/{MORTAR}.json",
       f"assets/{MOD}/textures/block/{MORTAR}.png",
       f"assets/{MOD}/textures/item/{MORTAR}.png"]
    # Slice 5: the altar, the brazier and the ten standing stones. The stones'
    # jar blockstates name the double-block `half` property; the port's stones
    # are one block each, so their blockstates are generated below instead.
    + [f"assets/{MOD}/blockstates/{name}.json" for name in (ALTAR, BRAZIER)]
    + [f"assets/{MOD}/models/block/{name}.json" for name in (ALTAR, BRAZIER)]
    + [f"assets/{MOD}/models/item/{name}.json" for name in STATION_BLOCKS]
    + [f"assets/{MOD}/textures/block/{name}.png" for name in (ALTAR, BRAZIER)]
    # The stones' block models (attuned has a bottom/top pair: the port keeps
    # the bottom, a full 16-high pillar, as its single state) and their bases.
    + [f"assets/{MOD}/models/block/{name}.json" for name in STONES
       if name != "attuned_standing_stone"]
    + ["assets/rootsclassic/models/block/attuned_standing_stone_bottom.json",
       "assets/rootsclassic/models/block/base_powered_standing_stone.json",
       "assets/rootsclassic/models/item/standing_stone_item.json"]
    + [f"assets/{MOD}/textures/block/{name}.png" for name in STONES
       if name != "attuned_standing_stone"]
    + ["assets/rootsclassic/textures/block/attuned_standing_stone_bottom.png",
       "assets/rootsclassic/textures/block/attuned_standing_stone_top.png"]
    # Slice 12: the Imbuer's blockstate, block and item models and textures.
    + [f"assets/{MOD}/blockstates/{IMBUER}.json",
       f"assets/{MOD}/models/block/{IMBUER}.json",
       f"assets/{MOD}/models/item/{IMBUER}.json",
       f"assets/{MOD}/textures/block/{IMBUER}.png",
       f"assets/{MOD}/textures/item/{IMBUER}.png"]
)

# Every carried item copies a vanilla item's components; the table below is
# what RootFoods/RootsRegistry/the items' classes give it.
TEMPLATES = {
    "blackcurrant": "minecraft:sweet_berries",
    "redcurrant": "minecraft:sweet_berries",
    "whitecurrant": "minecraft:sweet_berries",
    "elderberry": "minecraft:sweet_berries",
    "nightshade": "minecraft:sweet_berries",
    "old_root": "minecraft:sweet_berries",
    "verdant_sprig": "minecraft:iron_nugget",
    "infernal_bulb": "minecraft:stick",
    "dragons_eye": "minecraft:chorus_fruit",
    "rooty_stew": "minecraft:mushroom_stew",
    "fruit_salad": "minecraft:mushroom_stew",
    "healing_poultice": "minecraft:sweet_berries",
    "pestle": "minecraft:iron_nugget",
    # Both powders stack like a vanilla dust, and neither may be a block item:
    # `minecraft:redstone` as a template made the powder *place a redstone wire*
    # on the clicked block (measured 2026-11-21: a stone click with 3 growth
    # powders left 2 and a wire above), because the redstone item carries the wire
    # block. Sugar and gunpowder are plain 64-stack items. `mutating_powder` is
    # stacksTo(1) (RootsRegistry.MUTATING_POWDER), which `STACK_SIZE` states.
    "growth_powder": "minecraft:sugar",
    "mutating_powder": "minecraft:gunpowder",
    # Slice 3: plain items; the knife's durability is a component (see below),
    # and a plain item template keeps it from placing a block (slice 2's trap).
    "bark_knife": "minecraft:stick",
    # Slice 4: the powder stacks to one (RootsRegistry.SPELL_POWDER).
    "spell_powder": "minecraft:sugar",
    # Slice 12: the staff is a plain unstackable item (RootsRegistry.STAFF).
    "staff": "minecraft:stick",
}
for _bark in BARKS:
    TEMPLATES[_bark] = "minecraft:stick"
# Slice 26: each living tool takes the iron tool of its class (the living tier is
# iron-like: `#minecraft:incorrect_for_iron_tool`, speed 6.0, attack bonus 2.0).
for _tool in LIVING:
    TEMPLATES[_tool] = f"minecraft:iron_{_tool.removeprefix('living_')}"

# `minecraft:food` is `{nutrition, saturation}` where saturation is 2 x
# nutrition x Java's saturationModifier (apple: 4, 0.3 -> 2.4).
FOOD = {
    "blueberry": (4, 3.2),
    "old_root": (1, 0.2),
    "dragons_eye": (2, 0.4),
    "nightshade": (2, 0.4),
    "elderberry": (2, 0.4),
    "rooty_stew": (7, 14.0),
    "fruit_salad": (8, 14.4),
}
for _berry in ["blackcurrant", "redcurrant", "whitecurrant"]:
    FOOD[_berry] = (4, 3.2)

# The NeoForge compostables data map the jar ships, as 26.3 compostable
# providers (low 0.3, medium 0.65).
COMPOST = {
    "blackcurrant": "minecraft:compostable/low",
    "redcurrant": "minecraft:compostable/low",
    "whitecurrant": "minecraft:compostable/low",
    "elderberry": "minecraft:compostable/medium",
    "nightshade": "minecraft:compostable/medium",
}

HEAL = {"type": f"{MOD}:heal"}


def components(item: str) -> dict:
    """The item's component patch over its template."""
    out: dict = {}
    if item in FOOD:
        out["minecraft:food"] = {
            "nutrition": FOOD[item][0],
            "saturation": FOOD[item][1],
        }
    if item in COMPOST:
        out["minecraft:compostable"] = {"layers": COMPOST[item]}
    elif item in TEMPLATES and TEMPLATES[item] == "minecraft:sweet_berries":
        # The jar's compostables map does not list these; sweet berries compost.
        out["!minecraft:compostable"] = {}
    match item:
        case "redcurrant":
            out["minecraft:consumable"] = {
                "on_consume_effects": [HEAL | {"amount": 2.0}]
            }
        case "healing_poultice":
            out["minecraft:food"] = {
                "nutrition": 0,
                "saturation": 0.0,
                "can_always_eat": True,
            }
            out["minecraft:consumable"] = {
                "on_consume_effects": [HEAL | {"amount": 5.0}]
            }
        case "elderberry":
            out["minecraft:consumable"] = {
                "on_consume_effects": [{"type": "minecraft:clear_all_effects"}]
            }
        case "nightshade":
            out["minecraft:consumable"] = {
                "on_consume_effects": [
                    {
                        "type": "minecraft:apply_effects",
                        "probability": 1.0,
                        "effects": [
                            {
                                "id": "minecraft:poison",
                                "duration": 320,
                                "show_icon": True,
                                "show_particles": True,
                            }
                        ],
                    }
                ]
            }
        case "dragons_eye":
            # DragonsEyeItem: +/-16 blocks X/Z, one chorus-fruit teleport, a
            # one-second cooldown. 26.3 states it as a consume effect.
            out["minecraft:food"] = {"nutrition": 2, "saturation": 0.4}
            out["minecraft:consumable"] = {
                "on_consume_effects": [
                    {"type": "minecraft:teleport_randomly", "diameter": 32.0}
                ]
            }
            out["minecraft:use_cooldown"] = {"seconds": 1.0}
        case "infernal_bulb":
            # InfernalBulbItem.getBurnTime = 2400: blaze-rod time in 26.3.
            out["minecraft:cooking_fuel"] = {
                "burn_time": "minecraft:cooking/time_blaze_rod",
                "speed_multiplier": "minecraft:cooking/speed_default",
            }
        case "rooty_stew" | "fruit_salad":
            # The jar's item is stacksTo(1) with no bowl left behind. (The
            # template's bowl is what a *vanilla* stew leaves.)
            out["!minecraft:use_remainder"] = {}
        case "verdant_sprig":
            pass
        case "bark_knife":
            # itemBuilder().durability(64) (RootsRegistry.BARK_KNIFE).
            out["minecraft:max_damage"] = 64
        case "living_axe" | "living_hoe" | "living_pickaxe" | "living_shovel" | "living_sword":
            # RootsItemTier.LIVING: 192 durability, enchantment value 18, and
            # `Ingredient.EMPTY` (Living*Item.isValidRepairItem is false).
            out["minecraft:max_damage"] = 192
            out["minecraft:enchantable"] = {"value": 18}
            out["!minecraft:repairable"] = {}
    return out


# An item file names `max_stack_size` beside `template` (26.3 refuses it inside
# `components`, which is for block files).
# A damageable item must be unstackable in 26.3 ("Item cannot be both
# damageable and stackable"): upstream's knife inherits the default 64 stack,
# which the game refuses, so the port states 1.
STACK_SIZE = {
    "healing_poultice": 8,
    "pestle": 1,
    "mutating_powder": 1,
    "bark_knife": 1,
    "spell_powder": 1,
    "staff": 1,
}
# A tool is unstackable; the iron template already is, stated here like the knife.
for _tool in LIVING:
    STACK_SIZE[_tool] = 1


def item_decl(item: str) -> dict:
    decl = {"template": TEMPLATES[item]}
    if item in STACK_SIZE:
        decl["max_stack_size"] = STACK_SIZE[item]
    if components(item):
        decl["components"] = components(item)
    return decl


ITEM_DECLS = {item: item_decl(item) for item in ITEMS}

# Herbs are plain BushBlocks: one state on a vanilla flower template, which
# already has a flower's shape and no collision. A declared `shapes` override on
# a plant template left the block with an *empty* pick outline at this pin (the
# client's ray went straight through it and `ctl break` answered "no face …
# visible"), so the jar's 4x8x4 box is not declared; the template's flower
# outline stands in. Recorded in ../notes.md.
HERB_BLOCK = {"template": "minecraft:dandelion"}

# The mortar: a small pot with a block entity of its own. The spawner template
# is a vanilla `BaseEntityBlock` with no use behaviour of its own (the clicks
# are the port's Block Part) and no menu; its shape is overridden to the jar's
# 5..11 x 0..5 x 5..11 box, both outline and collision.
MORTAR_BLOCK = {
    "template": "minecraft:spawner",
    "properties": {
        "hardness": 1.0,
        "explosion_resistance": 0.0,
        "sounds": "minecraft:stone",
        "occludes": False,
    },
    "item": True,
    "shapes": {"default": [[0.3125, 0.0, 0.3125, 0.6875, 0.3125, 0.6875]]},
    "collision_shapes": {"default": [[0.3125, 0.0, 0.3125, 0.6875, 0.3125, 0.6875]]},
}

# Slice 5's station blocks. The altar's jar shape is six joined boxes (a broad
# table with four legs), the brazier's a 10x12x10 pot and every stone an
# 8x16x8 pillar. They all have block entities, so all use the spawner template
# (a BaseEntityBlock with no use behaviour or menu of its own).
_PROPERTIES = {
    "hardness": 1.0,
    "explosion_resistance": 0.0,
    "sounds": "minecraft:stone",
    "occludes": False,
}


def _station(shapes, item=True):
    return {
        "template": "minecraft:spawner",
        "properties": _PROPERTIES,
        "item": item,
        "shapes": {"default": shapes},
        "collision_shapes": {"default": shapes},
    }


ALTAR_BLOCK = _station([
    [0.0, 0.5, 0.0, 1.0, 0.75, 1.0],
    [0.25, 0.0, 0.25, 0.75, 0.5, 0.75],
    [0.125, 0.25, 0.125, 0.375, 0.5, 0.375],
    [0.625, 0.25, 0.125, 0.875, 0.5, 0.375],
    [0.625, 0.25, 0.625, 0.875, 0.5, 0.875],
    [0.125, 0.25, 0.625, 0.375, 0.5, 0.875],
])
BRAZIER_BLOCK = _station([[0.1875, 0.0, 0.1875, 0.8125, 0.75, 0.8125]])
STONE_BLOCK = _station([[0.25, 0.0, 0.25, 0.75, 1.0, 0.75]])
# Slice 12: the Imbuer's jar shape is a 6x2x6 pedestal (`Block.box(5,0,5,11,2,11)`).
IMBUER_BLOCK = _station([[0.3125, 0.0, 0.3125, 0.6875, 0.125, 0.6875]])

RECIPES = {
    "pestle": {
        "type": "minecraft:crafting_shaped",
        "category": "equipment",
        "group": "pestle",
        "key": {"X": "minecraft:diorite"},
        "pattern": ["  X", "XX ", "XX "],
        "result": {"count": 1, "id": f"{MOD}:pestle"},
    },
    "pestle2": {
        "type": "minecraft:crafting_shaped",
        "category": "equipment",
        "group": "pestle",
        "key": {"X": "minecraft:diorite"},
        "pattern": ["X  ", " XX", " XX"],
        "result": {"count": 1, "id": f"{MOD}:pestle"},
    },
    "rooty_stew": {
        "type": "minecraft:crafting_shapeless",
        "category": "food",
        "ingredients": ["#c:crops/wheat", "minecraft:bowl", f"{MOD}:old_root"],
        "result": {"count": 1, "id": f"{MOD}:rooty_stew"},
    },
    "fruit_salad": {
        "type": "minecraft:crafting_shapeless",
        "category": "food",
        "ingredients": [
            "minecraft:melon",
            "minecraft:melon",
            "minecraft:melon",
            "minecraft:apple",
            "minecraft:bowl",
            f"{MOD}:elderberry",
            f"{MOD}:whitecurrant",
            f"{MOD}:blackcurrant",
            f"{MOD}:redcurrant",
        ],
        "result": {"count": 1, "id": f"{MOD}:fruit_salad"},
    },
    "healing_poultice": {
        "type": "minecraft:crafting_shapeless",
        "category": "food",
        "ingredients": [
            f"{MOD}:redcurrant",
            "minecraft:paper",
            f"{MOD}:pestle",
            f"{MOD}:verdant_sprig",
        ],
        "result": {"count": 2, "id": f"{MOD}:healing_poultice"},
    },
    # Slice 2. Note the shape: 26.3 takes a bare item or tag string in
    # `ingredients`, never the 1.21.1 `{"item": …}` object (a bare object is
    # refused by the recipe codec).
    "growth_powder": {
        "type": "minecraft:crafting_shapeless",
        "category": "misc",
        "ingredients": [
            "#c:seeds/wheat",
            "minecraft:short_grass",
            "#c:dusts/redstone",
            f"{MOD}:pestle",
        ],
        "result": {"count": 4, "id": f"{MOD}:growth_powder"},
    },
    "mutating_powder": {
        "type": "minecraft:crafting_shapeless",
        "category": "misc",
        "ingredients": [
            f"{MOD}:growth_powder",
            f"{MOD}:growth_powder",
            f"{MOD}:growth_powder",
            f"{MOD}:growth_powder",
            "#c:nether_stars",
            "#c:crops/nether_wart",
            f"{MOD}:pestle",
        ],
        "result": {"count": 1, "id": f"{MOD}:mutating_powder"},
    },
    # Slice 3: DruidKnifeItem's recipe, 26.3 shape (bare item/tag strings).
    "bark_knife": {
        "type": "minecraft:crafting_shaped",
        "category": "equipment",
        "key": {
            "P": "#minecraft:planks",
            "S": "#c:rods/wooden",
            "V": "#minecraft:saplings",
        },
        "pattern": [" VV", "VPV", "SV "],
        "result": {"count": 1, "id": f"{MOD}:bark_knife"},
    },
    # Slice 4: the mortar, the station the component recipes are ground in.
    "mortar": {
        "type": "minecraft:crafting_shaped",
        "category": "misc",
        "key": {"X": "#c:stones"},
        "pattern": ["X X", "X X", " X "],
        "result": {"count": 1, "id": f"{MOD}:mortar"},
    },
    # Slice 5: the stations and the two stone patterns, the jar's own shapes.
    "altar": {
        "type": "minecraft:crafting_shaped",
        "category": "misc",
        "key": {
            "B": f"{MOD}:verdant_sprig",
            "C": "minecraft:chiseled_stone_bricks",
            "F": "minecraft:poppy",
            "G": "#c:storage_blocks/gold",
            "S": "#c:stones",
        },
        "pattern": ["BFB", "SGS", " C "],
        "result": {"count": 1, "id": f"{MOD}:altar"},
    },
    "brazier": {
        "type": "minecraft:crafting_shaped",
        "category": "misc",
        "key": {
            "C": "minecraft:cauldron",
            "I": "#c:ingots/iron",
            "S": "#c:strings",
            "X": "#c:rods/wooden",
        },
        "pattern": ["ISI", "ICI", "IXI"],
        "result": {"count": 1, "id": f"{MOD}:brazier"},
    },
    "mundane_standing_stone": {
        "type": "minecraft:crafting_shaped",
        "category": "misc",
        "key": {
            "B": "minecraft:stone_bricks",
            "L": "#c:storage_blocks/lapis",
            "S": "#c:stones",
        },
        "pattern": ["SBS", "BLB", "SBS"],
        "result": {"count": 1, "id": f"{MOD}:mundane_standing_stone"},
    },
    "attuned_standing_stone": {
        "type": "minecraft:crafting_shaped",
        "category": "misc",
        "key": {
            "D": "#c:gems/diamond",
            "N": "minecraft:nether_brick",
            "S": "#c:stones",
        },
        "pattern": ["SNS", "NDN", "SNS"],
        "result": {"count": 1, "id": f"{MOD}:attuned_standing_stone"},
    },
    # Slice 12: the Imbuer, 26.3 shape (bare item/tag strings).
    "imbuer": {
        "type": "minecraft:crafting_shaped",
        "category": "misc",
        "key": {
            "L": "#minecraft:logs",
            "S": "minecraft:chiseled_stone_bricks",
            "X": "#c:rods/wooden",
        },
        "pattern": ["X X", "LSL"],
        "result": {"count": 1, "id": f"{MOD}:imbuer"},
    },
}

# `#c:crops/wheat` is a NeoForge convention tag 26.3 does not ship; the port
# writes it for the mod's own recipe (carry-pipeline.md 4.6).
TAGS = {
    "data/c/tags/item/crops/wheat.json": {"values": ["minecraft:wheat"]},
    # The three convention tags slice 2's recipes name, as NeoForge declares
    # them and 26.3 does not ship (carry-pipeline.md 4.6).
    "data/c/tags/item/seeds/wheat.json": {"values": ["minecraft:wheat_seeds"]},
    "data/c/tags/item/dusts/redstone.json": {"values": ["minecraft:redstone"]},
    "data/c/tags/item/nether_stars.json": {"values": ["minecraft:nether_star"]},
    "data/c/tags/item/crops/nether_wart.json": {"values": ["minecraft:nether_wart"]},
    # Slice 3's knife recipe names the wooden-rod convention tag, as NeoForge
    # declares it (stick and bamboo) and 26.3 does not ship.
    "data/c/tags/item/rods/wooden.json": {
        "values": ["minecraft:stick", "minecraft:bamboo"]
    },
    # Slice 4's mortar recipe names the stone convention tag.
    "data/c/tags/item/stones.json": {
        "values": [
            "minecraft:stone",
            "minecraft:granite",
            "minecraft:diorite",
            "minecraft:andesite",
            "minecraft:deepslate",
            "minecraft:tuff",
        ]
    },
    # Slice 5's station recipes name these NeoForge convention tags.
    "data/c/tags/item/storage_blocks/gold.json": {
        "values": ["minecraft:gold_block"]
    },
    "data/c/tags/item/storage_blocks/lapis.json": {
        "values": ["minecraft:lapis_block"]
    },
    "data/c/tags/item/ingots/iron.json": {"values": ["minecraft:iron_ingot"]},
    "data/c/tags/item/strings.json": {"values": ["minecraft:string"]},
    "data/c/tags/item/gems/diamond.json": {"values": ["minecraft:diamond"]},
    # Slice 14: the two vanilla damage-type tags the jar puts its fire type in.
    # The jar's files list all four of its types; this port carries only `fire`,
    # so only that entry is written (an unresolved entry warns at load).
    "data/minecraft/tags/damage_type/is_fire.json": {
        "replace": False,
        "values": ["rootsclassic:fire"],
    },
    "data/minecraft/tags/damage_type/bypasses_armor.json": {
        "replace": False,
        "values": ["rootsclassic:fire"],
    },
}

LANG_KEYS = (
    ["itemGroup.rootsclassic"]
    + [f"block.{MOD}.{name}" for name in HERBS + [MORTAR] + STATION_BLOCKS]
    + [f"item.{MOD}.{name}" for name in ITEMS]
)

def herb_loot(name: str) -> dict:
    return {
        "type": "minecraft:block",
        "random_sequence": f"{MOD}:blocks/{name}",
        "pools": [
            {
                "bonus_rolls": 0.0,
                "rolls": 1.0,
                # 26.3: one typed condition per pool, not a list of wrappers.
                "condition": {"type": "minecraft:survives_explosion"},
                "entries": [{"type": "minecraft:item", "name": f"{MOD}:{name}"}],
            }
        ],
    }


def generated(lang: dict[str, str]) -> dict[str, bytes]:
    """Every file the carry writes beyond the jar's verbatim bytes."""
    files: dict[str, bytes] = {}
    for name in HERBS:
        files[f"data/{MOD}/horizon/block/{name}.json"] = _json(HERB_BLOCK)
        files[f"data/{MOD}/loot_table/blocks/{name}.json"] = _json(
            herb_loot(name)
        )
    files[f"data/{MOD}/horizon/block/{MORTAR}.json"] = _json(MORTAR_BLOCK)
    files[f"data/{MOD}/loot_table/blocks/{MORTAR}.json"] = _json(herb_loot(MORTAR))
    # Slice 5: the altar, the brazier and the ten stones are blocks with an
    # item; their jar blockstates are single-variant (the stones' are written
    # here because the jar's name the double-block half property).
    for name in STATION_BLOCKS:
        decl = (
            ALTAR_BLOCK
            if name == ALTAR
            else BRAZIER_BLOCK
            if name == BRAZIER
            else IMBUER_BLOCK
            if name == IMBUER
            else STONE_BLOCK
        )
        files[f"data/{MOD}/horizon/block/{name}.json"] = _json(decl)
        files[f"data/{MOD}/loot_table/blocks/{name}.json"] = _json(herb_loot(name))
        if name in STONES:
            model = "attuned_standing_stone_bottom" if name == "attuned_standing_stone" else name
            files[f"assets/{MOD}/blockstates/{name}.json"] = _json(
                {"variants": {"": {"model": f"{MOD}:block/{model}"}}}
            )
    for item in ITEMS:
        files[f"data/{MOD}/horizon/item/{item}.json"] = _json(ITEM_DECLS[item])
        files[f"assets/{MOD}/items/{item}.json"] = _json(
            {"model": {"type": "minecraft:model", "model": f"{MOD}:item/{item}"}}
        )
    for name, recipe in RECIPES.items():
        files[f"data/{MOD}/recipe/{name}.json"] = _json(recipe)
    for name, tag in TAGS.items():
        files[name] = _json(tag)
    files[f"data/{MOD}/horizon/creative_tab/{MOD}.json"] = _json(
        {
            "title": "itemGroup.rootsclassic",
            "icon": f"{MOD}:dragons_eye",
            "items": [f"{MOD}:{name}" for name in HERBS + [MORTAR] + STATION_BLOCKS + ITEMS],
        }
    )
    files[f"assets/{MOD}/lang/en_us.json"] = _json(
        {key: lang[key] for key in LANG_KEYS if key in lang}
    )
    return files


def _json(value: object) -> bytes:
    return (json.dumps(value, indent=2) + "\n").encode()


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--jar", type=Path, default=DEFAULT_JAR)
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()

    digest = hashlib.sha1(args.jar.read_bytes()).hexdigest()
    if digest != JAR_SHA1:
        print(f"{args.jar}: SHA-1 {digest} is not the ATM10 file {JAR_SHA1}", file=sys.stderr)
        return 1

    with zipfile.ZipFile(args.jar) as jar:
        lang = json.loads(jar.read(f"assets/{MOD}/lang/en_us.json"))
        wanted = generated(lang)
        for name in VERBATIM:
            wanted[name] = jar.read(name)

    missing = [key for key in LANG_KEYS if key not in lang]
    if missing:
        print(f"the jar's lang has no key {missing}", file=sys.stderr)
        return 1

    changed = 0
    for name, data in sorted(wanted.items()):
        path = ROOT / name
        current = path.read_bytes() if path.exists() else None
        if current == data:
            continue
        changed += 1
        print(("would write " if args.check else "write ") + name)
        if not args.check:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(data)

    print(
        f"{len(wanted)} files, {changed} {'pending' if args.check else 'written'}"
        f" (jar sha1 {digest})"
    )
    return 1 if args.check and changed else 0


if __name__ == "__main__":
    raise SystemExit(main())
