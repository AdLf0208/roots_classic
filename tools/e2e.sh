#!/usr/bin/env bash
# In-game check for Roots Classic slice 1: the three herbs, the forage table and
# the herbs' first uses, Minecraft 26.3 (26.3 prepared resources).
#
# STATUS (2026-11-18, SDK format): the port is one flat `.hmod` now — there is no
# `.hnmod` and no embedded content — so this scenario needs a game the launcher
# built with the package in it:
#
#     horizon-launcher native-build ports/rootsclassic --instance <i> --trust-native-code
#     GAME=<that horizon-client> tools/e2e.sh
#
# `--dev-mod` is still not used: the content half (`assets/`, `data/`) ships
# inside the same `.hmod` as the code, and the game installs both.
#
# The retired bundle's legs are gated behind `EMBEDDED=1` (default 0) and cannot
# run against the flat package: they needed the AE2 embedding — an `.hnmod` that
# wrote `mixins/<id>/data/<id>-content.hmod` into `.horizon-cache/` at start —
# and they assert that file byte for byte. With `EMBEDDED=0` the scenario is:
# Launch 1 (offscreen renderer, The End, the launcher-built game, and a config
# that makes every forage roll certain):
#   1. the content half loads and the three herbs bind, place on dirt and drop
#      themselves when broken, and a herb refuses stone as its ground;
#   2. the forage table: short grass -> old root, wheat age 7 -> verdant sprig,
#      nether wart age 3 -> infernal bulb, a chorus flower -> dragon's eye,
#      oak leaves -> one of the five berries;
#   3. controls: a young wheat age 0, a young nether wart age 0, stone, and
#      leaves broken with shears (they drop themselves) forage nothing;
#   4. the herbs' eaten effects: redcurrant heals 2, healing poultice heals 5,
#      elderberry clears effects, nightshade poisons, the dragon's eye
#      teleports, and old root (no effect) changes no health;
#   5. the jar's recipes craft in a real table, with wrong-ingredient controls
#      staying empty.
# Launch 2 (the same world settings, chances set to 0): the same five breaks
# forage nothing — the config drives the table, it is not a fixed chance.
#
# Slice 2 adds the powder chain (0.2.1):
#   6. growth powder on dirt makes grass and is spent; on stone nothing changes
#      and nothing is spent; on a young wheat it advances the age and is spent;
#   7. the three mutations, each in its dimension with its effect and exactly
#      its two or three ingredients summoned as item entities: the flare orchid
#      (Nether, fire resistance, netherrack ring, Fire ticks on the player), the
#      midnight bloom (The End, obsidian two below, slowness, skipTicks=200) and
#      the radiant daisy (Overworld at noon, night vision, blindness);
#   8. their controls: no fire resistance, a bystander item entity in the box
#      and midnight instead of noon each leave the vanilla flower alone, and the
#      powder is spent even when nothing matched (the jar's own behaviour).
#
# NEGATIVE=1 / SELFTEST=1 keeps the scenario but expects a berry from shears
# (and a mutation without fire resistance), so the run MUST fail: the controls
# are not vacuous.
#
# Slice 3 adds the bark knife (0.2.2):
#   9. an oak log gives one oak bark, wears the knife by exactly one and (strip
#      chance 1) becomes stripped_oak_log; a birch log's axis=x survives, and
#      the screenshot of it goes to $SHOT_DIR when set;
#  10. controls: stone is not peeled and does not wear the knife;
#  11. a knife given at 63 damage breaks on its last peel instead of surviving.
#
# Slice 4 adds the mortar (0.2.3):
#  12. the mortar places from its item and takes four ingredients plus a root,
#      one item per slot (read back with /data get block); the pestle grinds
#      them into one dropped spell powder whose stack carries the recipe's
#      effect, and every slot is empty afterwards;
#  13. a wrong-recipe control grinds nothing and keeps its slots (the
#      SELFTEST inversion expects the drop);
#  14. a tuning dust is refused with no root and under an old root alone
#      (capacity 0) and taken under a verdant sprig (1), and the powder then
#      carries efficiency 1;
#  15. an empty-hand click drops the highest slot.
#
# Slice 5 adds the altar, the rituals and the standing stones (0.2.4):
#  16. the altar places from its item; with the level-2 stone pattern (eight
#      mundane + four attuned) three ingredients are inserted (read back with
#      /data get block), a sneak empty-hand click starts the ritual, and 200
#      ticks later the crafting ritual's aesthetic standing stone drops and
#      the altar is empty;
#  17. a wrong-pattern control (one attuned stone removed) starts nothing and
#      keeps its three items (the SELFTEST inversion expects the consumption);
#  18. the level-0 grow ritual with four lit braziers holding its four
#      incenses bone-meals a 9x9 wheat field, empties the altar and consumes
#      the braziers' incense;
#  19. the healer standing stone gives a nearby pig the regeneration effect.
#
# Slice 6 adds the summoning family (0.2.5):
#  20. the chicken summoning ritual on the level-1 pattern (eight mundane
#      stones) with two braziers holding its two incenses summons exactly one
#      chicken at the altar and empties the altar; the grow ritual's braziers
#      are still burning and empty around it and must not block the start;
#  21. a wrong-ingredient control summons nothing and keeps its three items
#      (the SELFTEST=summon family counterfactual inverts the chicken count
#      and must fail).
#
# Slice 7 adds the rain family (0.2.6):
#  22. cause_rain with its one incense turns the weather to rain; banish_rain
#      with its two turns it back; an altar without its incense starts nothing
#      and keeps the items (the SELFTEST=rain family counterfactual inverts the
#      weather assertion and must fail).
# Slice 8 adds the sacrifice family (0.2.7):
#  23. sacrifice on the level-2 pattern (flint + iron_sword + bone, blaze_powder
#      + dark_oak_bark in two braziers) takes a cow in its box from 10 health to
#      0 and drops one seed; the same altar without incense starts nothing,
#      leaves the cow untouched and drops nothing (the SELFTEST=sacrifice
#      family counterfactual inverts the seed assertion and must fail).
# Slice 10 adds the time shift family (0.2.9):
#  24. time shift with its clock incense moves the shared day clock (the
#      Overworld's) 1000 ticks, read in the Overworld before/after while the
#      ritual runs in the End, and leaves the End's own fixed clock where it
#      was; a wrong altar ingredient starts nothing and keeps the clock (the
#      SELFTEST=time_shift family counterfactual inverts the shift and must
#      fail).
# Slice 11 adds the brazier's empty-hand clicks (0.2.10):
#  25. a lit brazier ignores a plain empty-hand click; a sneak click puts it out
#      and keeps the incense; the unlit brazier keeps it on a sneak click (the
#      jar shows its name) and gives it back on a plain one, into the inventory
#      (the SELFTEST=brazier family counterfactual inverts the put-out and must
#      fail).
# Slice 12 adds the staff, the mana and the imbuer (0.2.11):
#  26. a staff carrying the allium spell hurts a cow for 5 and spends one use;
#  27. casts keep landing until the mana is empty, then the same cast is refused
#      (the cow keeps its health, no use is spent), and after the mana
#      regenerates the cast hurts again (the SELFTEST=staff family counterfactual
#      inverts the refusal and must fail);
#  28. launch 2 reads the saved `horizon:attachments` mana back (the port's
#      attachment persisted through the world save);
#  29. the imbuer takes a wooden rod and a spell powder and drops a staff
#      carrying the powder's spell (potency included), with its slots empty.
# Slice 14 adds the nether wart component (0.2.13):
#  30. a nether wart staff (potency 1) takes 8 health from a cow in the box and
#      ignites it (~140 ticks), while a control cow outside the box keeps its
#      health and does not burn (the SELFTEST=nether_wart family counterfactual
#      inverts the ignite and must fail).
# Slice 15 adds the dandelion component (0.2.14):
#  31. a dandelion staff launches a NoAI cow at the aim point along the caster's
#      look with a 1.0 lift at potency 0 and 1.5 at potency 1, while a control
#      cow outside the box stays at rest (the SELFTEST=dandelion family
#      counterfactual inverts the launch and must fail).
# Slice 16 adds the chorus component (0.2.15):
#  32. a chorus staff moves the caster 8 blocks along its level look (16 at
#      potency 1) without changing y (the SELFTEST=chorus family counterfactual
#      inverts the move and must fail).
# Slice 17 adds the peony component (0.2.16):
#  33. ten flowers around the caster heal exactly 5 at potency 0, and with no
#      flowers a potency-1 cast heals exactly 2 (the SELFTEST=peony family
#      counterfactual inverts the heal and must fail).
# Slice 18 adds the lilac component (0.2.17):
#  34. a potency-3 cast aimed straight down grows the nether wart under the
#      caster and its four neighbours, leaving a wart outside the cross at
#      age 0, bone-meals a wheat, and still grows the wart beside an aimed
#      stone block (the jar's `&&` chain short-circuits - a fixed defect);
#      the SELFTEST=lilac family counterfactual inverts the age rise and must fail.
# Slice 19 adds the sunflower component (0.2.18):
#  35. a potency-0 cast with a zombie and two cows in the box: the zombie loses
#      5, burns and is weakened and slowed (amplifier 2), each cow loses exactly
#      3 (the jar's running total would give the second 8), a cow outside the
#      box is untouched (the SELFTEST=sunflower family counterfactual inverts
#      the first loss and must fail).
# Slice 20 adds the azure bluet component (0.2.19):
#  36. the tier differential: an obsidian block (needs diamond) aimed at with a
#      potency-0 staff (iron tier) stays, the same block with a potency-2 staff
#      (netherite tier) is destroyed, and bedrock stays even at potency 3 (its
#      destroy speed is -1) (the SELFTEST=azure_bluet family counterfactual
#      inverts the destruction and must fail).
# Slice 21 adds the white tulip component (0.2.20):
#  37. a potency-0 cast hurts a NoAI cow in the box by 5 and slows it
#      (200 ticks, amplifier 0), a cow outside the box is untouched (the
#      SELFTEST=white_tulip family counterfactual inverts the first loss and
#      must fail).
# Slice 22 adds the blue orchid component (0.2.21):
#  38. a cast aimed at a grass block turns it (and the block above it) to dirt,
#      writes the decoration ring's always-drawn neighbours, lifts a NoAI cow in
#      the box to Motion[1] >= 0.65 and leaves a cow outside the box at rest (the
#      SELFTEST=blue_orchid family counterfactual inverts the block change and
#      must fail).
# Slice 23 adds the pink tulip component (0.2.22):
#  39. the player is wounded to 14 in survival, two NoAI cows stand in the box
#      and one outside: a potency-0 cast takes each near cow 10 -> 7 and heals
#      the player 14 -> 16 exactly once (the jar heals inside the target loop
#      and would read 18), the outside cow is untouched (the SELFTEST=pink_tulip
#      family counterfactual inverts the heal and must fail).
# Slice 24 adds the lily pad component (0.2.23):
#  40. a cast aimed at a stone block waters the five positions of the cross above
#      it (the block above and its west/east/north/south neighbours), read in one
#      `blocks` command right after the cast, while a sixth position outside the
#      cross stays air (the SELFTEST=lily_pad family counterfactual inverts the
#      first write and must fail).
# Slice 25 adds the radiant daisy component (0.2.24):
#  41. a potency-0 cast's beam hurts the first NoAI cow on its line (1000
#      health, exactly -12) and blinds it (minecraft:blindness on its effect
#      list), while a cow off the beam's line keeps its health (the
#      SELFTEST=radiant_daisy family counterfactual inverts the first loss and
#      must fail).
# Slice 26 adds the poisonous potato component (0.2.25):
#  42. a poisonous potato staff's stepped ray names the floor beside a NoAI cow
#      and a real (not visual-only) lightning bolt strikes it: the cow takes one
#      5-health hit per bolt flash (vanilla: 1..=3 flashes, so 5/10/15) while a
#      cow 18 blocks away keeps its health (the SELFTEST=poisonous_potato family
#      counterfactual inverts the first loss and must fail). The target is a
#      1000-health NoAI cow (a 10-health one dies to a two-flash bolt, measured
#      in 50712046095), and the pin's bolt adds one tick to the cow's fire
#      counter (it ignites only when that lands on 0), so the burn is recorded,
#      not asserted.
# Slice 26 adds the living tools (0.2.26):
#  43. a living pickaxe at damage 50 breaks a stone block and reads exactly 51
#      (one wear), then repairs itself back below 51 within a bounded 1200
#      ticks (the jar's 1/80 per-tick self-repair), while an iron pickaxe at the
#      same damage breaks the same block to 51 and stays 51 after 200 ticks
#      (the plain-tool control: the repair is the living tool's extra effect).
#      The SELFTEST=living_tool family counterfactual inverts the repair and
#      must fail. The wear read can race a repair, so it retries the break
#      bounded instead of weakening the exact assertion.
# The slice's count reads (the ritual's drop, the pestle's powder, the summoned
# mob) wait until the count reaches the expected value, bounded: two hosted runs
# read a just-spawned entity a tick too early on different pre-existing legs.
set -euo pipefail

CLONE=${CLONE:-$PWD}
PORT=${PORT:-$CLONE}
SHARED=$CLONE/ports/_shared/bin/horizon-c666da0
CTL=${CTL:-$SHARED/horizon-ctl}
GAME=${GAME:-$PORT/target/horizon-cargo/fast/horizon-client}
RES=${RES:-${HORIZON_RES:-/home/adlf/Desktop/horizon/.local/horizon-client/26.3}}
SOCK=${SOCK:-/tmp/opencode/rootsclassic-e2e.sock}
NEGATIVE=${NEGATIVE:-0}
SELFTEST=${SELFTEST:-0}
# 1 only for the retired 0.1.0 bundle's embedded-content legs (see STATUS above).
EMBEDDED=${EMBEDDED:-0}
MOD=rootsclassic
FLARE=$MOD:flare_orchid
BLOOM=$MOD:midnight_bloom
DAISY=$MOD:radiant_daisy
OLD_ROOT=$MOD:old_root
SPRIG=$MOD:verdant_sprig
BULB=$MOD:infernal_bulb
EYE=$MOD:dragons_eye
POULTICE=$MOD:healing_poultice
BERRY_IDS="$MOD:blackcurrant $MOD:redcurrant $MOD:whitecurrant $MOD:elderberry $MOD:nightshade"

[ -x "$CTL" ] || { echo "missing horizon-ctl: $CTL" >&2; exit 1; }
[ -x "$GAME" ] || { echo "missing horizon-client: $GAME" >&2; exit 1; }
[ -d "$RES/assets" ] || { echo "missing prepared resources: $RES" >&2; exit 1; }
[ -f "$PORT/horizon-mod.toml" ] || { echo "missing package manifest: $PORT/horizon-mod.toml" >&2; exit 1; }
if [ "$EMBEDDED" = 1 ]; then
    # Retired bundle only: the content half must be the built `.hmod`, or the game would load a
    # stale copy and that run would prove nothing.
    [ -f "$PORT/content/rootsclassic.hmod" ] \
        || { echo "EMBEDDED=1 needs the retired content/rootsclassic.hmod" >&2; exit 1; }
    EMBED=$PORT/mixins/rootsclassic/data/rootsclassic-content.hmod
    cmp -s "$EMBED" "$PORT/content/rootsclassic.hmod" \
        || { echo "$EMBED is not the built content/rootsclassic.hmod" >&2; exit 1; }
fi

say() { echo "== $* =="; }
fail() { echo "FAIL: $*" >&2; exit 1; }
# The marker the hosted inverted-SELFTEST step looks for (template contract):
# the generic SELFTEST=1 inversion prints "(selftest, must fail)", a named
# family inversion "(selftest: must fail)". Only the inversion points below
# print it - an unrelated failure must never look like the expected one.
selftest_marker() { if [ "${SELFTEST:-0}" = 1 ]; then printf '(selftest, must fail)'; else printf '(selftest: must fail)'; fi; }

SCRATCH=$(mktemp -d "${E2E_TMP:-/tmp/opencode}"/rootsclassic-home.XXXXXX)
export HORIZON_HOME=$SCRATCH/game
export HORIZON_LAUNCHER_HOME=$SCRATCH/launcher
export XDG_DATA_HOME=$SCRATCH/data
export XDG_CONFIG_HOME=$SCRATCH/config
export HORIZON_NO_AUDIO=1
mkdir -p "$(dirname "$SOCK")" "$SCRATCH/config" "$SCRATCH/game"
rm -f "$SOCK"
# `Game::native_config_dir()` is `config/` in the game folder, which is the
# process's working directory: this is where the port writes and reads it.
cd "$SCRATCH"
# Retired bundle only (EMBEDDED=1): it wrote its embedded content into `.horizon-cache/` in the
# game's working directory; `--game-dir` makes the game `set_current_dir` into `$SCRATCH/game`,
# so the cache lives there, not beside this script's cwd.
CACHE_DIR=$SCRATCH/game/.horizon-cache
EMBEDDED_FILE=$CACHE_DIR/rootsclassic-embedded-content.hmod

ctl() { "$CTL" --socket "$SOCK" "$@"; }
end() { ctl command "execute in minecraft:the_end run $1"; }
health() {
    # A transient ctl read is a retry, not a slice failure (run 50485267376
    # aborted here with no FAIL line); a persistent one still aborts loudly
    # through the original unguarded read below.
    local i out
    for i in 1 2 3 4 5; do
        if out=$(ctl effects 2>/dev/null | jq -r '.health' 2>/dev/null) && [ -n "$out" ] && [ "$out" != null ]; then
            echo "$out"
            return 0
        fi
        ctl wait 2 >/dev/null 2>&1 || true
    done
    ctl effects | jq -r '.health'
}
pos() { ctl state | jq -c '.player.position'; }
effects() { ctl effects | jq -c '[.effects.active[].id]'; }
block_name() { ctl block "$1" "$2" "$3" | jq -r '.block // "unknown"'; }
# The scenario runs one survival player through every leg for minutes with no
# natural regeneration, and several legs fall from height: a dead player turns
# every later ctl into a silent no-op (measured on the hosted runner
# 2026-12-16). Resistance 5 is full damage immunity; re-grant it after every
# effect clear.
resist() { ctl command "effect give @s minecraft:resistance 999999 4 true" >/dev/null 2>&1 || true; }
revive() { ctl command "effect give @s minecraft:instant_health 1 4" >/dev/null 2>&1 || true; resist; }

settle() {
    local last=-1 cur pend i
    for i in $(seq 1 60); do
        cur=$(ctl state | jq -r '.chunks // 0')
        pend=$(ctl state | jq -r '.streaming.queued // 0')
        [ "$cur" = "$last" ] && [ "$pend" = 0 ] && return 0
        last=$cur
        ctl wait 10 >/dev/null
    done
}
write_config() { # old_root sprig bulb eye berries [strip]
    # `Game::native_config_dir()` is `config/` in the game's working directory;
    # write it both beside the scratch cwd and under `--game-dir`, so the test
    # does not depend on which of the two the launcher hands the game.
    local dir
    for dir in "$SCRATCH/config" "$SCRATCH/game/config"; do
        mkdir -p "$dir"
        cat > "$dir/rootsclassic-common.toml" <<EOF
# Settings related to actual gameplay-affecting features
[items]
	oldRootDropChance = $1
	verdantSprigDropChance = $2
	infernalStemDropChance = $3
	dragonsEyeDropChance = $4
	berriesDropChance = $5
	barkKnifeBlockStripChance = ${6:-0.3}
[magic]
	staffUses = 65
EOF
    done
}

launch() { # world
    # No `--dev-mod`: the herbs, the items and the recipes are the package's own `assets/` and
    # `data/`, installed because the launcher built this game with the mod.
    "$CTL" --socket "$SOCK" launch \
        --game "$GAME" --world "$1" --seed 20261109 --creative --offscreen --wait \
        --game-dir "$SCRATCH/game" --resources "$RES" \
        --render-distance 4
    ctl wait-ready 180
}

stop() {
    ctl quit >/dev/null 2>&1 || true
    sleep 2
    rm -f "$SOCK"
}

cleanup() {
    local status=$?
    ctl quit >/dev/null 2>&1 || true
    sleep 1
    rm -rf "$SCRATCH" || true
    echo "EXIT:$status"
}
trap cleanup EXIT

arena() {
    # The floor is wide enough that the dragon's-eye teleport (+/-16 blocks)
    # always lands on it, and the chunks stay loaded.
    end "forceload add -16 -16 64 48"
    # Wide enough for the dragon's eye's +/-16 blocks in both axes: a landing
    # outside the floor drops the player into the End's void.
    end "fill -8 119 -20 48 119 40 minecraft:stone"
    end "tp @s 20.5 120 12.5"
    end "difficulty peaceful"
    end "gamerule spawn_mobs false"
    end "gamerule random_tick_speed 0"
    end "gamerule natural_health_regeneration false"
    # The arena stands over the End's central island, where the dragon lives; the breaks
    # below run in survival, and one unlucky strafe killed the player mid-scenario (a
    # flaky run, not a mod failure). Clearing the level removes the boss and any enderman.
    end "kill @e[type=!player]" >/dev/null 2>&1 || true
    for _ in $(seq 1 30); do
        [ "$(ctl state | jq -r '.dimension')" = minecraft:the_end ] && break
        ctl wait 10
    done
    [ "$(ctl state | jq -r '.dimension')" = minecraft:the_end ] \
        || fail "the player is in $(ctl state | jq -r '.dimension'), not The End"
    ctl wait-ready 180 >/dev/null
    ctl wait 20 >/dev/null
    settle
}

# Puts one item in the main hand deterministically: `ctl give` can land in the
# main inventory, where `ctl select ITEM` cannot reach it. A command answers
# `ok:true` even when it refuses, so the hand is verified and a plain give is
# the fallback.
hold() { # item [count]
    ctl command "clear @s" >/dev/null
    reply=$(ctl command "item replace entity @s hotbar.0 with $1 ${2:-1}" 2>&1) || true
    ctl wait 2 >/dev/null
    ctl select 1 >/dev/null || fail "cannot select slot 1"
    ctl wait 2 >/dev/null
    held=$(data_get SelectedItem)
    case "$held" in
        *"$1"*) return 0 ;;
    esac
    echo "hold: item replace answered $reply; the hand held $held - trying give" >&2
    give_reply=$(ctl command "give @s $1 ${2:-1}" 2>&1) || true
    ctl wait 4 >/dev/null
    ctl select 1 >/dev/null || fail "cannot select slot 1 after give"
    ctl wait 2 >/dev/null
    held=$(data_get SelectedItem)
    case "$held" in
        *"$1"*) return 0 ;;
        *) fail "cannot put $1 in the hand: item replace $reply, give $give_reply, held $held" ;;
    esac
}

# Breaks a block in survival from two blocks away and prints the ctl reply.
break_block() { # x y z [held]
    ctl command "gamemode survival @s" >/dev/null
    if [ -n "${4:-}" ]; then
        hold "$4"
    else
        ctl command "clear @s" >/dev/null
    fi
    # One block away: a herb's outline is 4x8x4 pixels and from two blocks the
    # client's ray can pass over it entirely ("no face ... is visible").
    # Both halves of the position: a client-only tp leaves the server's body
    # behind and the break is refused "out of reach" (measured hosted 2026-12-16).
    goto_spot "$1.5" 120 "$(($3 + 1)).5"
    ctl wait 4 >/dev/null
    # Aim into the block rather than at its centre: the block centre grazes a
    # herb's top edge.
    ctl look-at "$1.5" "$2.1" "$3.5" >/dev/null
    ctl wait 3 >/dev/null
    # One retry aimed at the block itself: the client's ray and the server's
    # block are one tick apart, so a first click can land before the aim does.
    ctl break "$1" "$2" "$3" && return 0
    ctl look-at block "$1" "$2" "$3" >/dev/null
    ctl wait 4 >/dev/null
    ctl break "$1" "$2" "$3"
}

# `bc` prints "2.0", so numeric comparisons go through awk.
diff_is() { # before after want
    awk -v a="$1" -v b="$2" -v d="$3" 'BEGIN { exit !((b - a > d - 0.05) && (b - a < d + 0.05)) }'
}
is_gt() { awk -v a="$1" -v b="$2" 'BEGIN { exit !(a > b) }'; }

dropped() { # reply item -> count
    echo "$1" | jq -r --arg i "$2" '.drops[$i] // 0'
}

berries_in() { # reply -> total of the five berries
    local total=0 item count
    for item in $BERRY_IDS; do
        count=$(dropped "$1" "$item")
        total=$((total + count))
    done
    echo "$total"
}

no_herb() { # label reply
    local label=$1 reply=$2 item count
    for item in "$OLD_ROOT" "$SPRIG" "$BULB" "$EYE"; do
        count=$(dropped "$reply" "$item")
        [ "$count" = 0 ] || fail "$label foraged $count $item"
    done
    count=$(berries_in "$reply")
    [ "$count" = 0 ] || fail "$label foraged $count berries"
}

expect_drop() { # label reply item want
    local got
    got=$(dropped "$2" "$3")
    [ "$got" = "$4" ] || fail "$1: expected $4 $3, got $got"
    echo "$1 PASS: $got $3"
}

# ---- slice 2 helpers: dimensions, item entities, the player file -----------
# Run a command in another dimension (`execute in <dim> run ...`).
at() { ctl command "execute in $1 run $2" >/dev/null; }
# Item entities of one id / mobs of one type near the player.
count_items() { ctl entities 10 item | jq -r --arg i "$1" '[.entities[]? | select(.item.item == $i)] | length'; }
mobs_of() { ctl entities 10 "$1" | jq -r '(.entities // []) | length'; }
# A ritual's drop or a summoned mob appears on the server tick and the client
# learns it a tick or two later, so one fixed read can race the sync (measured:
# two hosted runs failed on different pre-existing legs this way). Read the
# count until it reaches WANT, bounded, and let the caller assert the value.
await_items() { # item want
    local i got
    for i in $(seq 1 20); do
        got=$(count_items "$1")
        [ "$got" -ge "$2" ] && break
        ctl wait 5 >/dev/null
    done
    echo "$got"
}
await_have() { # item want - the same bounded read over entities + inventory
    local i got
    for i in $(seq 1 20); do
        got=$(have_item "$1")
        [ "$got" -ge "$2" ] && break
        ctl wait 5 >/dev/null
    done
    echo "$got"
}
await_mobs() { # type want
    local i got
    for i in $(seq 1 20); do
        got=$(mobs_of "$1")
        [ "$got" -ge "$2" ] && break
        ctl wait 5 >/dev/null
    done
    echo "$got"
}
dimension() { ctl state | jq -r '.dimension'; }
# Wait until the player is in DIM (`execute in ... run tp` moves them).
enter() { # dim
    local i
    for i in $(seq 1 40); do
        [ "$(dimension)" = "$1" ] && return 0
        ctl wait 10 >/dev/null
    done
    fail "the player is in $(dimension), not $1"
}
count_of() { ctl inventory | jq -r --arg i "$1" '.counts[$i] // 0'; }
items_near() { ctl entities 8 item | jq -r '(.entities // []) | length'; }
# An item that exists at all: in the inventory or still on the floor nearby.
# The hand-off between a dropped item entity and the inventory is a client
# sync race (a taken item can read 0 in the inventory for a tick while its
# entity is already gone), so a leg that asserts "the drop happened" counts
# both instead of one side of that race.
have_item() { echo $(( $(count_of "$1") + $(count_items "$1") )); }
# One item entity nothing picks up, from the jar's own `AABB` scan box.
summon_item() { # dim x y z item [count]
    at "$1" "summon item $2 $3 $4 {Item:{id:\"$5\",count:${6:-1}},PickupDelay:32767s,Age:-32768s}"
}
# Aim at a point. The mutations aim *inside* a flower's outline, not at its top
# face: a ray that grazes the face only (the ring stands at the same height)
# passes over the flower and lands on the netherrack behind it.
aim_point() { # x y z
    ctl look-at "$1" "$2" "$3" >/dev/null 2>&1 \
        || fail "cannot aim at point $1 $2 $3: $(ctl looking-at 2>&1)"
    ctl wait 3 >/dev/null
}
# Stand at a spot, verifying it: a `tp` that lands elsewhere leaves the next click
# "out of reach" and reads like a port failure.
goto_spot() { # x y z
    local i ix iy iz pos under
    # A dead player is a corpse: no tp moves it, and every later ctl is a
    # silent no-op while the world keeps running in the respawned dimension
    # (measured run 50301369112: the player fell through the arena floor, died
    # in the void and the growth leg ran in the Overworld). Respawn first; the
    # server tp below then moves the player back into the arena (the End).
    ctl respawn >/dev/null 2>&1 || true
    for i in 1 2 3 4 5 6 7 8; do
        # Repair an open floor BEFORE the tp: a player placed over air falls
        # while the position is read (measured: y - 2.7 after eight ticks), and
        # the next iteration raced that fall. The y can be fractional (an item
        # entity's own position, e.g. 121.0): every use here takes its integer
        # part (run 50489163507 aborted in the raw `$2` arithmetic).
        ix=${1%.*}; iy=${2%.*}; iz=${3%.*}
        under=$(block_name "$ix" "$((iy - 1))" "$iz" 2>/dev/null || true)
        case "$under" in
            minecraft:air|unknown|"")
                echo "goto_spot: no floor at $ix $((iy - 1)) $iz ($under), dim $(dimension); placing stone" >&2
                end "setblock $ix $((iy - 1)) $iz minecraft:stone" >/dev/null 2>&1 || true ;;
        esac
        # Both halves: `ctl tp` moves the client's own body (which sends its
        # position back), the console `/tp` moves the server's. With only one of
        # the two the other side snaps it back a few blocks, which is how a
        # click later answered "out of reach" after a verified goto (measured
        # on the hosted runner, 2026-12-16).
        ctl tp "$1" "$2" "$3" >/dev/null 2>&1 || true
        # A server-side teleport, as the vanilla `/tp` runs it - in the arena's
        # own dimension, so a player who ended elsewhere is brought back.
        end "tp @s $1 $2 $3" >/dev/null 2>&1 || true
        # A transient ctl failure is a retry, not a slice failure: read what
        # there is and let the loop decide (run 50471793468 aborted here).
        ctl wait 8 >/dev/null 2>&1 || true
        pos=$(ctl state 2>/dev/null | jq -c '.player.position' 2>/dev/null || true)
        pos=${pos:-null}
        python3 - "$1" "$2" "$3" "$pos" <<'PY' && return 0
import json, math, sys
x, y, z = (float(v) for v in sys.argv[1:4])
try:
    here = json.loads(sys.argv[4])
except (ValueError, TypeError):
    raise SystemExit(1)
raise SystemExit(0 if here and math.dist((x, y, z), here) < 1.0 else 1)
PY
        echo "goto_spot retry $i at $1 $2 $3: floor $under, pos $pos" >&2
    done
    fail "the player never reached $1 $2 $3 (at $pos, floor $under, dim $(dimension))"
}

# Right-click a block's face, with one retry: the client's ray and the server's
# block are a tick apart, so the first click can land before the aim does (the
# herbs' `break_block` has the same retry for the same reason).
click_block() { # x y z face
    local reply
    if reply=$(ctl interact "$1" "$2" "$3" "$4" 2>&1); then
        return 0
    fi
    echo "interact retry: $reply" >&2
    ctl look-at block "$1" "$2" "$3" "$4" >/dev/null 2>&1 || true
    ctl wait 4 >/dev/null
    reply=$(ctl interact "$1" "$2" "$3" "$4" 2>&1) && return 0
    echo "interact reply: $reply" >&2
    echo "  player $(ctl state | jq -c '{position, dimension, screen}') looking-at $(ctl looking-at 2>&1)" >&2
    return 1
}
grown_age() { ctl block 10 120 16 | jq -r '.state' | sed -n 's/.*age=\([0-9]*\).*/\1/p'; }
netherrack_ring() {
    local spot
    for spot in 5,4 3,4 4,3 4,5 5,3 3,5 3,3 5,5; do
        at minecraft:the_nether "setblock ${spot%,*} 120 ${spot#*,} minecraft:netherrack"
    done
}
# One entity tag through `/data get entity @s`: the mutation's side effects are
# entity tags (`Fire`, `NeoForgeData`) that `ctl state`/`ctl effects` do not
# report. The reply is the command's chat line.
data_get() { ctl command "data get entity @s $1" | jq -r '.chat[0] // ""'; }
# The `s` number in "… has the following entity data: 400s".
data_short() { # path
    data_get "$1" | sed -n 's/.*data: \(-\?[0-9][0-9]*\)s.*/\1/p'
}
# A block's full state string (`minecraft:oak_log[axis=y]`), or `unknown`.
block_state() { ctl block "$1" "$2" "$3" | jq -r '.state // "unknown"'; }
# The held stack's stored damage (`SelectedItem`'s component); 0 when it has none.
held_damage() {
    local damage
    damage=$(data_get SelectedItem | sed -n 's/.*"minecraft:damage": \([0-9][0-9]*\).*/\1/p' | head -1)
    echo "${damage:-0}"
}
# Walk onto a dropped item and pick it up: nothing pulls items to a player, so
# go where the item entity actually is (its own reported position), falling
# back to the top face of the block it dropped on.
pickup() { # item x y z (the block it was dropped on)
    local item=$1 x=$2 y=$3 z=$4 pos px py pz try
    for try in 1 2 3 4 5; do
        [ "$(count_of "$item")" -gt 0 ] && return 0
        pos=$(ctl entities 12 item | jq -r --arg i "$item" \
            '[.entities[] | select(.item.item == $i) | (.position // .pos)] | first // empty | @csv' 2>/dev/null | tr -d '"')
        if [ -n "$pos" ]; then
            IFS=, read -r px py pz <<< "$pos"
            goto_spot "$px" "$py" "$pz"
        else
            goto_spot "$x.5" "$((y + 1))" "$z.5"
        fi
        ctl wait 10 >/dev/null
    done
    return 0
}


# =========================================================== launch 0 (control, retired)
# The retired bundle's control: the same binary with the embedded content made unavailable
# (`.horizon-cache` a plain file), so the ids must be unknown. The flat package has no embedded
# content, so this leg only runs with `EMBEDDED=1` against the 0.1.0 bundle.
if [ "$EMBEDDED" = 1 ]; then
say "launch 0 (control): the same game with no embedded content file"
rm -rf "$CACHE_DIR"
: > "$CACHE_DIR"
launch RootsClassicControl
if ctl give "$OLD_ROOT" 1 >/dev/null 2>&1; then
    fail "give $OLD_ROOT succeeded without the embedded content, so it is not what loads the ids"
fi
# The End's void, so "stayed air" cannot be a lucky Overworld coordinate.
ctl command "execute in minecraft:the_end run tp @s 30.5 120 6.5" >/dev/null
ctl wait 10 >/dev/null
ctl setblock 30 120 6 "$FLARE" >/dev/null 2>&1 || true
[ "$(block_name 30 120 6)" = minecraft:air ] \
    || fail "$FLARE became $(block_name 30 120 6) without the embedded content"
[ -f "$CACHE_DIR" ] || fail "the control's .horizon-cache was replaced: the helper wrote its content"
echo "content control PASS: unknown ids refused, $CACHE_DIR untouched"
stop
rm -f "$CACHE_DIR"
fi

# =========================================================== launch 1
say "launch 1 (the launcher-built package, every forage roll certain)"
write_config 1 1 1 1 1 1.0
launch RootsClassicE2E
if [ "$EMBEDDED" = 1 ]; then
# Retired bundle only: it must have written its content out at startup, byte for byte.
[ -f "$EMBEDDED_FILE" ] || fail "the bundle did not write its embedded content to $EMBEDDED_FILE"
cmp -s "$EMBEDDED_FILE" "$PORT/content/rootsclassic.hmod" \
    || fail "the embedded content at $EMBEDDED_FILE differs from content/rootsclassic.hmod"
echo "embedded content PASS: $(wc -c < "$EMBEDDED_FILE" | tr -d ' ') B at $EMBEDDED_FILE, identical to content/rootsclassic.hmod"
fi
if ctl logs --lines 4000 2>/dev/null | grep -q "content mods not loaded"; then
    ctl logs --lines 4000 | grep "content mods not loaded" >&2
    fail "the package's content half did not load"
fi
echo "content mod loaded (no 'content mods not loaded')"
echo "config files: $(find "$SCRATCH" -name 'rootsclassic-common.toml' -printf '%p ' 2>/dev/null)"
arena

# ------------------------------------------------------------ the native hooks
say "native check: the consume hook heals for the jar's +2"
ctl command "gamemode survival @s" >/dev/null
ctl command "effect clear @s" >/dev/null
ctl command "damage @s 4 generic" >/dev/null
ctl wait 4
ctl command "gamemode creative @s" >/dev/null
ctl wait 2
before=$(health)
hold $MOD:redcurrant
ctl use-item --hold 2 >/dev/null
ctl wait 5
after=$(health)
echo "redcurrant heal probe: $before -> $after"
diff_is "$before" "$after" 2 \
    || fail "the consume hook did not heal +2 ($before -> $after): the native bundle is not running"
echo "native PASS: rootsclassic:heal ran"

# ------------------------------------------------------------ the herbs
say "registry: every carried id exists"
for id in "$FLARE" "$BLOOM" "$DAISY" $BERRY_IDS "$OLD_ROOT" "$SPRIG" "$BULB" "$EYE" \
          "$MOD:rooty_stew" "$MOD:fruit_salad" "$POULTICE" "$MOD:pestle" \
          "$MOD:bark_knife" "$MOD:oak_bark" "$MOD:spruce_bark" "$MOD:birch_bark" \
          "$MOD:jungle_bark" "$MOD:acacia_bark" "$MOD:dark_oak_bark" \
          "$MOD:mortar" "$MOD:spell_powder" "$MOD:staff" "$MOD:imbuer"; do
    ctl give "$id" 1 >/dev/null 2>&1 || fail "unknown item $id"
done
echo "registry PASS: 27 carried ids give"
ctl command "clear @s" >/dev/null

say "the three herbs place on dirt and drop themselves"
place_herb() { # x z item
    ctl command "gamemode creative @s" >/dev/null
    end "setblock $1 119 $2 minecraft:dirt" >/dev/null
    hold "$3" 4
    goto_spot "$1.5" 120 "$(($2 + 2)).5"
    ctl wait 4 >/dev/null
    # Right-click the dirt's top face with the herb in hand (the seed-planting
    # path Mystical Agriculture's e2e proved at this pin).
    ctl look-at block "$1" 119 "$2" up >/dev/null
    ctl wait 3 >/dev/null
    reply=$(ctl interact "$1" 119 "$2" up 2>&1) || { echo "interact reply: $reply"; fail "cannot use $3 on dirt"; }
    ctl wait 5 >/dev/null
    block_name "$1" 120 "$2"
}
for pair in "4 4 $FLARE" "5 4 $BLOOM" "6 4 $DAISY"; do
    set -- $pair
    state=$(place_herb "$1" "$2" "$3")
    [ "$state" = "$3" ] || fail "$3 placed as $state"
    echo "placed $state on dirt"
done
# Each herb drops itself on a survival break.
for pair in "4 4 $FLARE" "5 4 $BLOOM" "6 4 $DAISY"; do
    set -- $pair
    reply=$(break_block "$1" 120 "$2" 2>&1) || { echo "break reply: $reply"; fail "cannot break $3 at $1,$2"; }
    echo "$reply" | jq -c '{scenario:"herb break",block,block_before,drops}'
    expect_drop "$3 self-drop" "$reply" "$3" 1
done
ctl command "gamemode creative @s" >/dev/null

say "a herb refuses stone as its ground (the wrong-soil control)"
end "setblock 10 119 8 minecraft:stone"
hold "$FLARE"
goto_spot 10.5 120 10.5
ctl wait 4 >/dev/null
ctl look-at block 10 119 8 up >/dev/null
ctl wait 3 >/dev/null
ctl interact 10 119 8 up >/dev/null 2>&1 || true
ctl wait 5 >/dev/null
[ "$(block_name 10 120 8)" = minecraft:air ] \
    || fail "a flare orchid planted itself on stone: $(block_name 10 120 8)"
echo "wrong soil PASS: nothing on stone"

# ------------------------------------------------------------ the forage
say "forage: short grass -> old root; a young crop and stone forage nothing"
end "setblock 12 119 4 minecraft:dirt"
end "setblock 12 120 4 minecraft:short_grass"
ctl wait 4
reply=$(break_block 12 120 4 2>&1) || { echo "break reply: $reply"; fail "cannot break 12 120 4"; }
echo "$reply" | jq -c '{scenario:"short_grass",block,block_before,drops}'
echo "config files after the first break: $(find "$SCRATCH" -name 'rootsclassic-common.toml' -printf '%p ' 2>/dev/null)"
expect_drop "short_grass" "$reply" "$OLD_ROOT" 1
end "setblock 13 120 4 minecraft:stone"
ctl wait 4
reply=$(break_block 13 120 4 2>&1) || { echo "break reply: $reply"; fail "cannot break 13 120 4"; }
echo "$reply" | jq -c '{scenario:"stone control",block,block_before,drops}'
no_herb "stone" "$reply"
echo "stone control PASS: nothing foraged"

say "forage: a grown crop -> verdant sprig; a young one -> nothing"
end "fill 16 119 2 18 119 2 minecraft:farmland[moisture=7]"
end "setblock 16 120 2 minecraft:wheat[age=7]"
end "setblock 18 120 2 minecraft:wheat[age=0]"
ctl wait 4
reply=$(break_block 16 120 2 2>&1) || { echo "break reply: $reply"; fail "cannot break 16 120 2"; }
echo "$reply" | jq -c '{scenario:"wheat age=7",block,block_before,drops}'
expect_drop "wheat age 7" "$reply" "$SPRIG" 1
reply=$(break_block 18 120 2 2>&1) || { echo "break reply: $reply"; fail "cannot break 18 120 2"; }
echo "$reply" | jq -c '{scenario:"wheat age=0",block,block_before,drops}'
no_herb "wheat age 0" "$reply"
echo "young crop control PASS: nothing foraged"

say "forage: ripe nether wart -> infernal bulb; young -> nothing"
end "fill 21 119 2 22 119 2 minecraft:soul_sand"
end "setblock 21 120 2 minecraft:nether_wart[age=3]"
end "setblock 22 120 2 minecraft:nether_wart[age=0]"
ctl wait 4
reply=$(break_block 21 120 2 2>&1) || { echo "break reply: $reply"; fail "cannot break 21 120 2"; }
echo "$reply" | jq -c '{scenario:"nether_wart age=3",block,block_before,drops}'
expect_drop "nether wart age 3" "$reply" "$BULB" 1
reply=$(break_block 22 120 2 2>&1) || { echo "break reply: $reply"; fail "cannot break 22 120 2"; }
echo "$reply" | jq -c '{scenario:"nether_wart age=0",block,block_before,drops}'
no_herb "nether wart age 0" "$reply"
echo "young wart control PASS: nothing foraged"

say "forage: a chorus flower -> dragon's eye"
# A chorus flower needs end stone under it, or the block update pops it.
end "setblock 25 119 4 minecraft:end_stone"
end "setblock 25 120 4 minecraft:chorus_flower"
ctl wait 4
reply=$(break_block 25 120 4 2>&1) || { echo "break reply: $reply"; fail "cannot break 25 120 4"; }
echo "$reply" | jq -c '{scenario:"chorus_flower",block,block_before,drops}'
expect_drop "chorus flower" "$reply" "$EYE" 1

say "forage: oak leaves by hand -> one berry; with shears -> the leaves, no berry"
end "fill 28 120 2 29 120 2 minecraft:oak_leaves"
ctl wait 4
reply=$(break_block 28 120 2 2>&1) || { echo "break reply: $reply"; fail "cannot break 28 120 2"; }
echo "$reply" | jq -c '{scenario:"oak leaves",block,block_before,drops}'
got=$(berries_in "$reply")
[ "$got" = 1 ] || fail "oak leaves by hand dropped $got berries, expected 1"
echo "leaves PASS: $got berry"
reply=$(break_block 29 120 2 minecraft:shears 2>&1) || { echo "break reply: $reply"; fail "cannot break 29 120 2 minecraft:shears"; }
echo "$reply" | jq -c '{scenario:"oak leaves, shears",block,block_before,drops}'
sheared=$(dropped "$reply" minecraft:oak_leaves)
[ "$sheared" = 1 ] || fail "shears dropped $sheared oak leaves, expected 1"
no_herb "leaves with shears" "$reply"
if [ "$NEGATIVE" = 1 ] || [ "$SELFTEST" = 1 ]; then
    got=$(berries_in "$reply")
    [ "$got" = 1 ] || fail "SELFTEST: shears foraged no berry (the control is alive) $(selftest_marker)"
fi
echo "shears control PASS: the leaves dropped, no berry"

# ------------------------------------------------------------ the eaten effects
say "the herbs' eaten effects: redcurrant +2, poultice +5, old root nothing"
ctl command "gamemode survival @s" >/dev/null
ctl command "effect clear @s" >/dev/null
ctl command "damage @s 10 generic" >/dev/null
ctl wait 4
ctl command "gamemode creative @s" >/dev/null
ctl wait 2
before=$(health)
hold $MOD:redcurrant
ctl use-item --hold 2 >/dev/null
ctl wait 5
after=$(health)
echo "redcurrant: $before -> $after"
is_gt "$after" "$before" || fail "the redcurrant healed nothing ($before -> $after)"
diff_is "$before" "$after" 2 || fail "the redcurrant healed $before -> $after, expected exactly +2"
echo "redcurrant PASS: $before -> $after"
ctl command "gamemode survival @s" >/dev/null
ctl command "damage @s 4 generic" >/dev/null
ctl wait 4
ctl command "gamemode creative @s" >/dev/null
ctl wait 2
before=$(health)
hold "$POULTICE"
ctl use-item --hold 2 >/dev/null
ctl wait 5
after=$(health)
echo "healing poultice: $before -> $after"
diff_is "$before" "$after" 5 || fail "the poultice healed $before -> $after, expected exactly +5"
echo "poultice PASS: $before -> $after"
before=$(health)
hold "$OLD_ROOT"
ctl use-item --hold 2 >/dev/null
ctl wait 5
after=$(health)
[ "$after" = "$before" ] || fail "old root changed health ($before -> $after)"
echo "old root control PASS: health stays $after"

say "elderberry clears effects; nightshade poisons"
ctl command "effect clear @s" >/dev/null
ctl command "effect give @s minecraft:poison 200 1" >/dev/null
ctl wait 3
effects | grep -q poison || fail "the poison control did not apply: $(effects)"
hold $MOD:elderberry
ctl use-item --hold 2 >/dev/null
ctl wait 5
effects | grep -q poison && fail "the elderberry left the poison: $(effects)"
echo "elderberry PASS: effects $(effects)"
ctl command "effect clear @s" >/dev/null
hold $MOD:nightshade
ctl use-item --hold 2 >/dev/null
ctl wait 5
effects | grep -q poison || fail "nightshade applied no poison: $(effects)"
echo "nightshade PASS: effects $(effects)"
ctl command "effect clear @s" >/dev/null

say "the dragon's eye teleports the eater"
# Creative for the teleport: it lands up to 16 blocks up or down, and a fall of
# that height would damage a survival player enough to matter (and a landing off
# the floor would be the void). The move is measured the same either way.
ctl command "gamemode creative @s" >/dev/null
ctl wait 2 >/dev/null
# A landing below the arena floor (y 104..118) used to be open air: the player
# fell into the void, died, respawned in the Overworld and every later leg ran
# there (measured on run 50274527338). Fill that shell so such a landing stands
# on stone; it is under the floor, where no other leg builds.
end "fill 12 100 -14 47 118 21 minecraft:stone" >/dev/null 2>&1 || true
before=$(pos)
moved=0
# The effect is vanilla's teleport_randomly: 16 candidate spots, and the entity
# keeps its place when none is accepted (measured: moved 0.34). The eye has a
# 20-tick cooldown, so each retry gives a fresh one and waits past it.
for attempt in 1 2 3; do
    hold "$EYE"
    ctl use-item --hold 2 >/dev/null
    ctl wait 25
    after=$(pos)
    moved=$(python3 - "$before" "$after" <<'PY'
import json, math, sys
a = json.loads(sys.argv[1]); b = json.loads(sys.argv[2])
print(round(math.dist(a, b), 2))
PY
)
    echo "dragon's eye attempt $attempt: $before -> $after (moved $moved)"
    is_gt "$moved" 1 && break
    before=$after
done
is_gt "$moved" 1 || fail "the dragon's eye did not move the player (moved $moved)"
echo "dragon's eye PASS: moved $moved blocks"
# The teleport is random (+/-16 blocks, and vertically too): it can land off the
# floor. Put the player back, rescue a death, and re-enter the End: a respawn
# puts the player at the Overworld spawn, and every later leg would silently
# run there instead.
ctl command "gamemode creative @s" >/dev/null
for attempt in 1 2 3; do
    if [ "$(ctl screen | jq -r '.screen // empty')" = dead ]; then
        ctl respawn >/dev/null 2>&1 || true
        ctl wait 10 >/dev/null
        ctl command "gamemode creative @s" >/dev/null
    fi
    end "tp @s 20.5 120 12.5"
    ctl wait 20 >/dev/null
    [ "$(dimension)" = minecraft:the_end ] && break
done
enter minecraft:the_end
ctl command "effect clear @s" >/dev/null

# ------------------------------------------------------------ recipes
say "the five recipes are registered (a known recipe id, or the file did not load)"
for recipe in pestle pestle2 rooty_stew fruit_salad healing_poultice; do
    reply=$(ctl command "recipe give @s rootsclassic:$recipe" 2>&1) || true
    case "$reply" in
        *'"ok":true'*) echo "recipe rootsclassic:$recipe exists" ;;
        *) fail "recipe rootsclassic:$recipe did not load: $reply" ;;
    esac
done

say "crafting: the jar's recipes in a real table, with wrong-ingredient controls"
# Survival, not creative: in creative the inventory screen is the creative page,
# which has no crafting grid.
ctl command "gamemode survival @s" >/dev/null
ctl command "effect clear @s" >/dev/null
ctl wait 5 >/dev/null
revive
python3 "$PORT/tools/craft_check.py" "$SOCK" "$CTL" 30 120 16 || {
    echo "content log around the recipes:"
    ctl logs --lines 800 2>/dev/null | grep -i "recipe\|rootsclassic" | tail -20 || true
    fail "craft_check.py failed"
}


# ------------------------------------------------------------ the powders (slice 2)
say "growth powder: dirt -> grass and the powder is spent; stone grows nothing and is free"
end "setblock 6 119 16 minecraft:dirt"
end "setblock 8 119 16 minecraft:stone"
end "setblock 10 119 16 minecraft:farmland[moisture=7]"
end "setblock 10 120 16 minecraft:wheat[age=0]"
ctl wait 6 >/dev/null
ctl command "gamemode survival @s" >/dev/null
ctl command "effect clear @s" >/dev/null
resist

hold $MOD:growth_powder 3
goto_spot 6.5 120 18.5
ctl look-at block 6 119 16 up >/dev/null
ctl wait 3 >/dev/null
before=$(count_of "$MOD:growth_powder")
click_block 6 119 16 up || fail "cannot use the growth powder on dirt"
ctl wait 6 >/dev/null
state=$(block_name 6 119 16)
after=$(count_of "$MOD:growth_powder")
[ "$state" = minecraft:grass_block ] || fail "growth powder on dirt gave $state, expected grass"
[ "$before" = 3 ] || fail "the growth powder leg started with $before in hand, expected 3"
[ "$after" = 2 ] || fail "growth powder on dirt: $before -> $after, expected one spent"
echo "growth powder PASS: dirt -> $state, powder $before -> $after"

hold $MOD:growth_powder 2
goto_spot 8.5 120 18.5
ctl look-at block 8 119 16 up >/dev/null
ctl wait 3 >/dev/null
before=$(count_of "$MOD:growth_powder")
click_block 8 119 16 up || true
ctl wait 6 >/dev/null
state=$(block_name 8 119 16)
after=$(count_of "$MOD:growth_powder")
[ "$state" = minecraft:stone ] || fail "growth powder turned stone into $state"
[ "$after" = "$before" ] || fail "growth powder on stone spent $before -> $after, expected nothing spent"
echo "stone control PASS: $state unchanged, powder stays $after"

hold $MOD:growth_powder 2
goto_spot 10.5 120 18.5
# A wheat at age 0 is two pixels tall: `look-at block … up` finds no face, so the
# click is aimed at a point inside the crop and made with `use-item`.
before=$(grown_age)
aim_point 10.5 120.06 16.5
ctl use-item >/dev/null 2>&1 || true
ctl wait 8 >/dev/null
if [ "$(grown_age)" = "$before" ]; then
    aim_point 10.5 120.06 16.5
    ctl use-item >/dev/null 2>&1 || true
    ctl wait 8 >/dev/null
fi
after=$(grown_age)
[ "$before" = 0 ] || fail "the wheat started at age $before, expected 0"
is_gt "$after" 0 || fail "the growth powder did not advance the young crop (age $before -> $after)"
[ "$(count_of "$MOD:growth_powder")" = 1 ] \
    || fail "growth powder on a growing crop left $(count_of "$MOD:growth_powder"), expected one of two"
echo "growing crop PASS: wheat age $before -> $after, one powder spent"

# ------------------------------------------------------------ the mutations
say "mutating powder: the flare orchid in the Nether"
at minecraft:the_nether "forceload add 0 0 15 15"
at minecraft:the_nether "fill 0 119 0 12 119 12 minecraft:stone"
at minecraft:the_nether "fill 0 120 0 12 124 12 minecraft:air"
at minecraft:the_nether "kill @e[type=!player]"
at minecraft:the_nether "setblock 4 119 4 minecraft:dirt"
at minecraft:the_nether "setblock 4 120 4 minecraft:blue_orchid"
netherrack_ring
# The ring blocks the line of sight from every side, so the player hovers above
# the flower and looks straight down: the flower is the first block below.
at minecraft:the_nether "tp @s 4.7 125 4.7"
enter minecraft:the_nether
ctl wait 20 >/dev/null
ctl command "effect clear @s" >/dev/null
resist
ctl command "effect give @s minecraft:fire_resistance 900" >/dev/null
for attempt in 1 2 3 4 5 6; do
    at minecraft:the_nether "tp @s 4.7 125 4.7"
    at minecraft:the_nether "setblock 4 120 4 minecraft:blue_orchid"
    at minecraft:the_nether "kill @e[type=item]"
    ctl wait 4 >/dev/null
    hold $MOD:mutating_powder 1
    summon_item minecraft:the_nether 5.5 122.5 4.5 minecraft:blaze_rod
    summon_item minecraft:the_nether 3.5 122.5 4.5 minecraft:lava_bucket
    ctl wait 6 >/dev/null
    echo "flare box before: $(items_near) item entities, block $(block_name 4 120 4)"
    echo "flare scene: dimension=$(dimension) effects=$(effects)"
    echo "flare ring: $(for spot in 5,4 3,4 4,3 4,5 5,3 3,5 3,3 5,5; do block_name "${spot%,*}" 120 "${spot#*,}"; done | tr '\n' ' ')"
    before=$(count_of "$MOD:mutating_powder")
    aim_point 4.5 120.2 4.5
    echo "flare aim: $(ctl looking-at 2>&1 | jq -c '{kind, block}' 2>/dev/null || true)"
    ctl use-item >/dev/null 2>&1 || true
    ctl wait 6 >/dev/null
    echo "flare after the click: powder $before -> $(count_of "$MOD:mutating_powder"), entities $(items_near)"
    [ "$(block_name 4 120 4)" = $MOD:flare_orchid ] && break
    echo "  attempt $attempt did not mutate; retrying" >&2
done
state=$(block_name 4 120 4)
after=$(count_of "$MOD:mutating_powder")
[ "$state" = $MOD:flare_orchid ] || fail "the blue orchid stayed $state, expected $MOD:flare_orchid"
[ "$(items_near)" = 0 ] || fail "the mutation left $(items_near) item entities behind"
[ "$before" = 1 ] || fail "the flare leg started with $before powders, expected 1"
[ "$after" = 0 ] || fail "mutating powder on a hit: $before -> $after, expected one spent"
echo "flare orchid PASS: $state, ingredients gone, powder $before -> $after"
fire=$(data_short Fire)
is_gt "${fire:-0}" 200 || fail "the flare orchid did not set the player on fire (Fire=$fire)"
echo "flare orchid PASS: the player burns (Fire=$fire ticks, /data get entity @s Fire)"

say "control: no fire resistance, so the same box leaves the blue orchid alone"
ctl command "effect clear @s" >/dev/null
resist
at minecraft:the_nether "setblock 4 120 4 minecraft:blue_orchid"
at minecraft:the_nether "tp @s 4.7 125 4.7"
hold $MOD:mutating_powder 1
summon_item minecraft:the_nether 5.5 122.5 4.5 minecraft:blaze_rod
summon_item minecraft:the_nether 3.5 122.5 4.5 minecraft:lava_bucket
ctl wait 6 >/dev/null
aim_point 4.5 120.2 4.5
ctl use-item >/dev/null 2>&1 || true
ctl wait 6 >/dev/null
state=$(block_name 4 120 4)
if [ "$state" = $MOD:flare_orchid ]; then
    fail "SELFTEST: without fire resistance the blue orchid mutated (the control is dead)"
fi
[ "$state" = minecraft:blue_orchid ] || fail "the control left $state, expected the blue orchid"
[ "$(count_of "$MOD:mutating_powder")" = 0 ] \
    || fail "a failed mutation left $(count_of "$MOD:mutating_powder"), expected the jar's one spent"
echo "no-resistance control PASS: $state kept, the powder is still spent"
at minecraft:the_nether "kill @e[type=item]"

say "control: a bystander item entity stops the mutation (the jar's exact match)"
ctl command "effect give @s minecraft:fire_resistance 900" >/dev/null
at minecraft:the_nether "tp @s 4.7 125 4.7"
hold $MOD:mutating_powder 1
summon_item minecraft:the_nether 5.5 122.5 4.5 minecraft:blaze_rod
summon_item minecraft:the_nether 3.5 122.5 4.5 minecraft:lava_bucket
summon_item minecraft:the_nether 4.5 122.5 5.5 minecraft:stick
ctl wait 6 >/dev/null
aim_point 4.5 120.2 4.5
ctl use-item >/dev/null 2>&1 || true
ctl wait 6 >/dev/null
state=$(block_name 4 120 4)
[ "$state" = minecraft:blue_orchid ] || fail "an extra item entity still mutated the flower into $state"
[ "$(items_near)" = 3 ] || fail "the refused mutation destroyed items: $(items_near) left of 3"
echo "extra-item control PASS: $state kept, all 3 entities still there"
at minecraft:the_nether "kill @e[type=item]"

say "mutating powder: the midnight bloom in The End"
at minecraft:the_end "setblock 10 118 12 minecraft:obsidian"
at minecraft:the_end "setblock 10 119 12 minecraft:dirt"
at minecraft:the_end "setblock 10 120 12 minecraft:poppy"
at minecraft:the_end "tp @s 10.7 120 12.7"
enter minecraft:the_end
ctl wait 10 >/dev/null
ctl command "effect clear @s" >/dev/null
resist
ctl command "effect give @s minecraft:slowness 900" >/dev/null
for attempt in 1 2 3 4 5 6; do
    # Position AND rotation server-side: a client look-at packet can race the
    # click, and the port reads the server's rotation for its ray (measured run
    # 50298385823: the client aim read the poppy's column while six server rays
    # took the dirt below it, so the mutation never matched).
    at minecraft:the_end "tp @s 10.7 120 12.7 135 78.7"
    at minecraft:the_end "setblock 10 120 12 minecraft:poppy"
    at minecraft:the_end "kill @e[type=item]"
    ctl wait 4 >/dev/null
    hold $MOD:mutating_powder 1
    ctl command "effect give @s minecraft:slowness 900" >/dev/null
    summon_item minecraft:the_end 11.5 122.5 12.5 minecraft:coal_block
    ctl wait 6 >/dev/null
    echo "bloom scene: dimension=$(dimension) effects=$(effects) block=$(block_name 10 120 12) below2=$(block_name 10 118 12) entities=$(items_near)"
    before=$(count_of "$MOD:mutating_powder")
    aim_point 10.5 120.2 12.5
    echo "bloom aim: $(ctl looking-at 2>&1 | jq -c '{kind, block}' 2>/dev/null || true)"
    ctl use-item >/dev/null 2>&1 || true
    ctl wait 6 >/dev/null
    echo "bloom after the click: powder $before -> $(count_of "$MOD:mutating_powder"), entities $(items_near)"
    [ "$(block_name 10 120 12)" = $MOD:midnight_bloom ] && break
    echo "  attempt $attempt did not mutate; retrying" >&2
done
state=$(block_name 10 120 12)
[ "$state" = $MOD:midnight_bloom ] || fail "the poppy stayed $state, expected $MOD:midnight_bloom (server pose: $(ctl command 'data get entity @s Pos' | jq -r '.chat[0] // ""') $(ctl command 'data get entity @s Rotation' | jq -r '.chat[0] // ""'))"
skip=$(data_get NeoForgeData)
case "$skip" in
    *RMOD_skipTicks*200*) ;;
    *) fail "the midnight bloom left the player's NeoForgeData as $skip, expected skipTicks 200" ;;
esac
echo "midnight bloom PASS: $state, NeoForgeData=$skip"

say "mutating powder: the radiant daisy in the Overworld at noon"
at minecraft:overworld "forceload add 0 0 15 15"
at minecraft:overworld "fill 0 100 0 12 100 12 minecraft:stone"
at minecraft:overworld "fill 0 101 0 12 105 12 minecraft:air"
at minecraft:overworld "kill @e[type=!player]"
at minecraft:overworld "setblock 4 100 4 minecraft:dirt"
at minecraft:overworld "setblock 4 101 4 minecraft:oxeye_daisy"
at minecraft:overworld "gamerule do_daylight_cycle false"
at minecraft:overworld "time set 6000"
at minecraft:overworld "tp @s 4.7 101 4.7"
enter minecraft:overworld
ctl wait 20 >/dev/null
noon=$(ctl state | jq -r '.time.time_of_day')
awk -v t="$noon" 'BEGIN { exit !(t > 5000 && t < 7000) }' \
    || fail "the Overworld time of day is $noon, outside the daisy's 5000..7000"
ctl command "effect clear @s" >/dev/null
resist
ctl command "effect give @s minecraft:night_vision 900" >/dev/null
for attempt in 1 2 3 4 5 6; do
    at minecraft:overworld "tp @s 4.7 101 4.7"
    at minecraft:overworld "setblock 4 101 4 minecraft:oxeye_daisy"
    at minecraft:overworld "kill @e[type=item]"
    ctl wait 4 >/dev/null
    hold $MOD:mutating_powder 1
    summon_item minecraft:overworld 5.5 103.5 4.5 minecraft:glowstone
    summon_item minecraft:overworld 3.5 103.5 4.5 minecraft:prismarine_crystals
    ctl wait 6 >/dev/null
    before=$(count_of "$MOD:mutating_powder")
    aim_point 4.5 101.2 4.5
    ctl use-item >/dev/null 2>&1 || true
    ctl wait 6 >/dev/null
    echo "daisy after the click: powder $before -> $(count_of "$MOD:mutating_powder"), block $(block_name 4 101 4)"
    [ "$(block_name 4 101 4)" = $MOD:radiant_daisy ] && break
    echo "  attempt $attempt did not mutate; retrying" >&2
done
state=$(block_name 4 101 4)
after=$(count_of "$MOD:mutating_powder")
[ "$state" = $MOD:radiant_daisy ] || fail "the oxeye daisy stayed $state, expected $MOD:radiant_daisy"
effects | grep -q blindness || fail "the radiant daisy applied no blindness: $(effects)"
[ "$before" = 1 ] || fail "the daisy leg started with $before powders, expected 1"
[ "$after" = 0 ] || fail "mutating powder on a hit: $before -> $after, expected one spent"
echo "radiant daisy PASS: $state, blindness applied, powder $before -> $after"

say "control: the same daisy box at midnight stays an oxeye daisy"
at minecraft:overworld "setblock 4 101 4 minecraft:oxeye_daisy"
at minecraft:overworld "time set 18000"
at minecraft:overworld "tp @s 4.7 101 4.7"
hold $MOD:mutating_powder 1
summon_item minecraft:overworld 5.5 103.5 4.5 minecraft:glowstone
summon_item minecraft:overworld 3.5 103.5 4.5 minecraft:prismarine_crystals
ctl wait 6 >/dev/null
aim_point 4.5 101.2 4.5
ctl use-item >/dev/null 2>&1 || true
ctl wait 6 >/dev/null
state=$(block_name 4 101 4)
[ "$state" = minecraft:oxeye_daisy ] || fail "at midnight the daisy mutated into $state"
echo "midnight control PASS: $state kept"
at minecraft:overworld "kill @e[type=item]"
at minecraft:the_end "tp @s 20.5 120 12.5"
enter minecraft:the_end
ctl command "gamemode creative @s" >/dev/null
ctl command "effect clear @s" >/dev/null
resist

# ------------------------------------------------------------ the bark knife (slice 3)
say "bark knife: an oak log gives its bark, wears the knife and strips (chance 1)"
ctl command "gamemode survival @s" >/dev/null
ctl command "effect clear @s" >/dev/null
resist
end "setblock 10 120 12 minecraft:oak_log"
ctl wait 4
hold $MOD:bark_knife 1
goto_spot 10.5 120 14.5
ctl look-at block 10 120 12 south >/dev/null
ctl wait 3
before=$(held_damage)
reply=$(ctl interact 10 120 12 south 2>&1) || reply="failed: $reply"
echo "oak interact: $reply (aim $(ctl looking-at 2>&1 | jq -c '{kind, block}' 2>/dev/null || true))"
ctl wait 10
state=$(block_state 10 120 12)
after=$(held_damage)
echo "oak held: $(data_get SelectedItem)"
# The bark drops at the log's centre, inside the still-solid log: remove it so
# the player can stand where the item is, or the walk-to pickup misses it.
end "setblock 10 120 12 minecraft:air" >/dev/null 2>&1 || true
ctl wait 2
pickup $MOD:oak_bark 10 120 12
bark=$(have_item $MOD:oak_bark)
echo "oak peel: state=$state damage=$before->$after bark=$bark strip=$(grep -h barkKnife "$SCRATCH/game/config/rootsclassic-common.toml" "$SCRATCH/config/rootsclassic-common.toml" 2>/dev/null | tr '\n' ' ')"
[ "$after" = "$((before + 1))" ] \
    || fail "the knife went $before -> $after damage, expected exactly one wear"
[ "$bark" = 1 ] \
    || fail "the oak log gave $bark oak bark, expected 1 (item entities near: $(items_near))"
[ "$state" = "minecraft:stripped_oak_log[axis=y]" ] \
    || fail "the oak log became $state, expected minecraft:stripped_oak_log[axis=y]"
echo "bark knife PASS: $state, 1 oak bark, damage $before -> $after"

say "bark knife: a birch log's axis survives the strip"
end "setblock 12 120 12 minecraft:birch_log[axis=x]"
ctl wait 4
goto_spot 12.5 120 14.5
ctl look-at block 12 120 12 south >/dev/null
ctl wait 3
click_block 12 120 12 south || fail "cannot use the bark knife on the birch log"
ctl wait 10
state=$(block_state 12 120 12)
[ "$state" = "minecraft:stripped_birch_log[axis=x]" ] \
    || fail "the birch log became $state, expected minecraft:stripped_birch_log[axis=x]"
if [ -n "${SHOT_DIR:-}" ]; then
    mkdir -p "$SHOT_DIR"
    ctl screenshot "$SHOT_DIR/bark-knife.png" >/dev/null 2>&1 || true
fi
end "setblock 12 120 12 minecraft:air" >/dev/null 2>&1 || true
ctl wait 2
pickup $MOD:birch_bark 12 120 12
[ "$(have_item $MOD:birch_bark)" = 1 ] \
    || fail "the birch log gave $(have_item $MOD:birch_bark) birch bark, expected 1"
echo "axis PASS: $state, 1 birch bark"

say "bark knife control: stone is not peeled and the knife does not wear"
end "setblock 14 120 12 minecraft:stone"
ctl wait 4
goto_spot 14.5 120 14.5
ctl look-at block 14 120 12 south >/dev/null
ctl wait 3
before=$(held_damage)
click_block 14 120 12 south || true
ctl wait 6
[ "$(block_state 14 120 12)" = minecraft:stone ] \
    || fail "the knife changed stone into $(block_state 14 120 12)"
[ "$(held_damage)" = "$before" ] \
    || fail "a stone click wore the knife ($before -> $(held_damage))"
echo "stone control PASS: minecraft:stone kept, damage stays $before"

say "bark knife: the last point of wear breaks it"
end "setblock 16 120 12 minecraft:spruce_log"
ctl wait 4
ctl command "clear @s" >/dev/null
reply=$(ctl command "item replace entity @s hotbar.0 with rootsclassic:bark_knife[minecraft:damage=63]" 2>&1) || true
echo "break setup item replace: $reply"
ctl wait 2
ctl select 1 >/dev/null
ctl wait 2
before=$(held_damage)
[ "$before" = 63 ] || fail "the nearly-broken knife reads damage $before, expected 63"
goto_spot 16.5 120 14.5
ctl look-at block 16 120 12 south >/dev/null
ctl wait 3
click_block 16 120 12 south || fail "cannot use the nearly-broken knife"
ctl wait 10
[ "$(count_of $MOD:bark_knife)" = 0 ] \
    || fail "the knife at 63 damage survived its last use ($(count_of $MOD:bark_knife) left)"
end "setblock 16 120 12 minecraft:air" >/dev/null 2>&1 || true
ctl wait 2
pickup $MOD:spruce_bark 16 120 12
[ "$(have_item $MOD:spruce_bark)" = 1 ] \
    || fail "the last peel gave $(have_item $MOD:spruce_bark) spruce bark, expected 1"
echo "break PASS: the knife at 63 wear broke on its last peel, 1 spruce bark"

# ------------------------------------------------------------ the mortar (slice 4)
MX=20; MY=120; MZ=12
say "mortar: place it from its item"
end "setblock $MX $((MY - 1)) $MZ minecraft:stone"
ctl command "gamemode creative @s" >/dev/null
hold $MOD:mortar 1
goto_spot "$MX.5" "$MY" "$((MZ + 2)).5"
ctl look-at block $MX $((MY - 1)) $MZ up >/dev/null
ctl wait 3
click_block $MX $((MY - 1)) $MZ up || fail "cannot place the mortar on the stone"
ctl wait 5
[ "$(block_name $MX $MY $MZ)" = $MOD:mortar ] \
    || fail "the mortar did not place: $(block_name $MX $MY $MZ)"
echo "mortar placed: $(block_state $MX $MY $MZ)"

block_data() { ctl command "data get block $1 $2 $3" | jq -r '.chat[0] // ""'; }
mortar_data() { block_data $MX $MY $MZ; }
in_mortar() { mortar_data | grep -q -- "$1"; }
insert_one() { # item
    hold "$1" 1
    echo "insert $1: hand=$(data_get SelectedItem)"
    click_block $MX $MY $MZ up || fail "cannot insert $1 into the mortar"
    ctl wait 3
    echo "insert $1: $(mortar_data)"
    in_mortar "$1" || fail "$1 is not in the mortar: $(mortar_data)"
}
# A leg starts from a brand-new mortar: air first (the old container scatters
# its stacks), then the block, whose block entity starts empty.
clear_above() { end "setblock $MX $((MY + 1)) $MZ minecraft:air" >/dev/null 2>&1 || true; }
fresh_mortar() {
    end "setblock $MX $MY $MZ minecraft:air" >/dev/null 2>&1 || true
    clear_above
    end "kill @e[type=item]" >/dev/null 2>&1 || true
    ctl wait 2
    end "setblock $MX $MY $MZ rootsclassic:mortar" >/dev/null 2>&1 || true
    ctl wait 3
    [ "$(block_name $MX $MY $MZ)" = $MOD:mortar ] || fail "no mortar at $MX $MY $MZ"
    if mortar_data | grep -q 'count:'; then
        fail "a fresh mortar holds items: $(mortar_data)"
    fi
    echo "fresh mortar: $(mortar_data)"
}
grind() {
    # A click can be accepted by the client yet miss on the server (measured
    # hosted run 50534443439: interact ok, no powder in 100 ticks). Re-hold
    # and re-click bounded; an empty mortar ignores the extra click, so this
    # only removes a silent miss, never an assertion.
    local try
    for try in 1 2 3; do
        hold $MOD:pestle 1
        click_block $MX $MY $MZ up || fail "cannot grind with the pestle"
        ctl wait 8
        if [ "$(have_item $MOD:spell_powder)" -ge "${1:-1}" ]; then return 0; fi
        echo "grind retry $try: the click left no powder"
    done
}
powders_near() { count_items "$MOD:spell_powder"; }
powder_data() { # the spell powder's stack NBT after a pickup
    if ctl select $MOD:spell_powder >/dev/null 2>&1; then
        # The selection is a client packet: the server's `data get` needs a tick.
        ctl wait 2
        data_get SelectedItem
    else
        data_get Inventory
    fi
}

say "mortar: four ingredients and a root, ground by the pestle"
for item in minecraft:allium minecraft:soul_sand minecraft:brown_mushroom rootsclassic:elderberry rootsclassic:old_root; do
    insert_one "$item"
done
end "kill @e[type=item]"
before=$(powders_near)
grind
after=$(await_have $MOD:spell_powder $((before + 1)))
[ "$((after - before))" = 1 ] \
    || fail "the pestle dropped $((after - before)) spell powders, expected 1"
for item in minecraft:allium minecraft:soul_sand minecraft:brown_mushroom rootsclassic:elderberry rootsclassic:old_root; do
    in_mortar "$item" && fail "$item stayed in the mortar after grinding: $(mortar_data)"
done
echo "grind PASS: one powder dropped, the mortar is empty"
pickup $MOD:spell_powder $MX $MY $MZ
[ "$(count_of $MOD:spell_powder)" = 1 ] \
    || fail "the ground powder was not picked up ($(count_of $MOD:spell_powder))"
powder=$(powder_data)
case "$powder" in
    *"rootsclassic:allium"*) ;;
    *) fail "the powder carries no allium effect: $powder" ;;
esac
echo "powder PASS: the allium effect is on the stack"

say "mortar: a redstone-tuned spell carries efficiency 1"
fresh_mortar
for item in minecraft:allium minecraft:soul_sand minecraft:brown_mushroom rootsclassic:elderberry rootsclassic:verdant_sprig minecraft:redstone; do
    insert_one "$item"
done
end "kill @e[type=item]"
grind
pickup $MOD:spell_powder $MX $MY $MZ
[ "$(count_of $MOD:spell_powder)" = 1 ] \
    || fail "the tuned powder was not picked up ($(count_of $MOD:spell_powder))"
powder=$(powder_data)
case "$powder" in
    *"efficiency: 1"*) ;;
    *) fail "the tuned powder carries no efficiency 1: $powder" ;;
esac
echo "tuned powder PASS: efficiency 1 on the stack"

say "mortar: a tuning dust needs a root with capacity"
fresh_mortar
hold minecraft:redstone 1
click_block $MX $MY $MZ up >/dev/null 2>&1 || true
ctl wait 3
echo "dust with no root: $(mortar_data)"
in_mortar minecraft:redstone && fail "a dust was taken with no root modifier"
# A refused dust falls through to the item's own use and may place a wire on
# top of the pot, which then blocks the next click's ray.
clear_above
insert_one rootsclassic:old_root
hold minecraft:redstone 1
click_block $MX $MY $MZ up >/dev/null 2>&1 || true
ctl wait 3
echo "dust under an old root: $(mortar_data)"
in_mortar minecraft:redstone && fail "a dust was taken under an old root alone (capacity 0)"
clear_above
insert_one rootsclassic:verdant_sprig
hold minecraft:redstone 1
click_block $MX $MY $MZ up >/dev/null 2>&1 || true
ctl wait 3
echo "dust under a sprig: $(mortar_data)"
in_mortar minecraft:redstone || fail "a dust was refused under a verdant sprig (capacity 1)"
echo "capacity PASS: refused at -1 and 0, taken at 1"

say "mortar control: a wrong ingredient grinds nothing"
fresh_mortar
for item in minecraft:allium minecraft:soul_sand minecraft:brown_mushroom minecraft:stick rootsclassic:old_root; do
    insert_one "$item"
done
end "kill @e[type=item]"
before=$(powders_near)
grind
after=$(powders_near)
echo "control after the grind: $(mortar_data)"
[ "$after" = "$before" ] || fail "a wrong recipe dropped $((after - before)) spell powders"
in_mortar minecraft:stick || fail "the control lost its stick: $(mortar_data)"
in_mortar rootsclassic:old_root || fail "the control lost its root: $(mortar_data)"
if [ "$NEGATIVE" = 1 ] || [ "$SELFTEST" = 1 ]; then
    [ "$after" != "$before" ] || fail "SELFTEST: the wrong recipe ground no powder (the control is alive) $(selftest_marker)"
fi
echo "wrong-recipe control PASS: nothing ground, the slots kept"

say "mortar: an empty-hand click drops the highest slot"
fresh_mortar
insert_one minecraft:poppy
end "kill @e[type=item]"
before=$(items_near)
ctl command "clear @s" >/dev/null
ctl wait 2
click_block $MX $MY $MZ up || fail "cannot drop from the mortar"
ctl wait 5
in_mortar minecraft:poppy && fail "the poppy stayed in the mortar: $(mortar_data)"
[ "$(items_near)" -gt "$before" ] || [ "$(count_of minecraft:poppy)" -gt 0 ] \
    || fail "the poppy was neither dropped nor picked up"
echo "drop PASS: the poppy left the mortar"
end "kill @e[type=item]" >/dev/null 2>&1 || true
ctl command "gamemode creative @s" >/dev/null

# ------------------------------------------------------------ the altar (slice 5)
AX=28; AY=120; AZ=12
altar_data() { block_data $AX $AY $AZ; }
altar_has() { altar_data | grep -q -- "$1"; }
sneak_click() { # x y z face
    local reply
    if reply=$(ctl interact "$1" "$2" "$3" "$4" --sneak 2>&1); then
        return 0
    fi
    echo "sneak interact retry: $reply" >&2
    ctl look-at block "$1" "$2" "$3" "$4" >/dev/null 2>&1 || true
    ctl wait 4
    reply=$(ctl interact "$1" "$2" "$3" "$4" --sneak 2>&1) && return 0
    echo "sneak interact reply: $reply" >&2
    return 1
}
altar_insert() { # item
    # The altar refuses an insert while a just-finished ritual's progress is
    # still non-zero, and a click can race the client's aim after a summon:
    # verify the readback and retry bounded (measured: the summon control's
    # first glass click landed nowhere, hosted run 50579605651).
    local i
    for i in 1 2 3 4; do
        hold "$1" 1
        ctl look-at block $AX $AY $AZ up >/dev/null 2>&1 || true
        ctl wait 3
        click_block $AX $AY $AZ up || fail "cannot insert $1 into the altar"
        ctl wait 3
        echo "altar after $1: $(altar_data)"
        altar_has "$1" && return 0
        echo "altar_insert: $1 did not land (attempt $i), retrying" >&2
    done
    fail "$1 is not in the altar: $(altar_data)"
}
altar_start() {
    ctl command "clear @s" >/dev/null
    ctl wait 2
    sneak_click $AX $AY $AZ up || fail "cannot sneak-click the altar"
    ctl wait 3
}
set_stones() { # 1 the mundane ring, 2 also the attuned ring
    local dx dz
    for dx in -3 3; do
        for dz in -3 3; do
            end "setblock $((AX + dx)) $AY $((AZ + dz)) rootsclassic:mundane_standing_stone"
        done
        end "setblock $((AX + dx)) $AY $AZ rootsclassic:mundane_standing_stone"
        end "setblock $AX $AY $((AZ + dx)) rootsclassic:mundane_standing_stone"
    done
    if [ "$1" = 2 ]; then
        for spot in "5 0" "-5 0" "0 5" "0 -5"; do
            set -- $spot
            end "setblock $((AX + $1)) $((AY + 1)) $((AZ + $2)) rootsclassic:attuned_standing_stone"
        done
    fi
}

say "altar: place it from its item"
end "setblock $AX $((AY - 1)) $AZ minecraft:stone"
ctl command "gamemode creative @s" >/dev/null
hold $MOD:altar 1
goto_spot "$((AX + 2)).5" "$AY" "$((AZ + 2)).5"
ctl look-at block $AX $((AY - 1)) $AZ up >/dev/null
ctl wait 3
click_block $AX $((AY - 1)) $AZ up || fail "cannot place the altar on the stone"
ctl wait 5
[ "$(block_name $AX $AY $AZ)" = $MOD:altar ] \
    || fail "the altar did not place: $(block_name $AX $AY $AZ)"
echo "altar placed: $(block_state $AX $AY $AZ)"

say "ritual: a level-2 crafting ritual drops its result and empties the altar"
set_stones 2
altar_insert rootsclassic:attuned_standing_stone
altar_insert minecraft:glowstone_dust
altar_insert minecraft:mossy_stone_bricks
before_data=$(altar_data)
echo "altar before the ritual: $before_data"
end "kill @e[type=item]" >/dev/null 2>&1 || true
ctl wait 2
# have_item, not count_items: the drop can be picked up by the player standing
# at the altar before the read, and then the item entity count is 0 forever
# (measured in the family run 50712046095, where the altar emptied correctly
# but the entity-only read said 0).
before=$(have_item $MOD:aesthetic_standing_stone)
altar_start
ctl wait 230
after_data=$(altar_data)
echo "altar after the ritual: $after_data"
after=$(await_have $MOD:aesthetic_standing_stone $((before + 1)))
[ "$((after - before))" = 1 ] \
    || fail "the ritual dropped $((after - before)) aesthetic standing stones, expected 1"
altar_data | grep -q 'count:' && fail "the altar kept its items: $after_data"
[ "$before_data" != "$after_data" ] || fail "the altar's data did not change"
echo "ritual PASS: one aesthetic standing stone dropped, the altar is empty"

say "altar control: a wrong stone pattern starts nothing and keeps its items"
end "setblock $((AX + 5)) $((AY + 1)) $AZ minecraft:air"
altar_insert rootsclassic:attuned_standing_stone
altar_insert minecraft:glowstone_dust
altar_insert minecraft:mossy_stone_bricks
end "kill @e[type=item]" >/dev/null 2>&1 || true
ctl wait 2
before=$(have_item $MOD:aesthetic_standing_stone)
altar_start
ctl wait 230
after=$(have_item $MOD:aesthetic_standing_stone)
altar_data | grep -q 'count:' || fail "the control altar lost its items: $(altar_data)"
[ "$after" = "$before" ] || fail "the wrong pattern dropped $((after - before)) stones"
echo "wrong-pattern control PASS: nothing started, the items kept"
if [ "$NEGATIVE" = 1 ] || [ "$SELFTEST" = 1 ]; then
    altar_data | grep -q 'count:' || fail "SELFTEST: the wrong pattern consumed no items (the control is alive) $(selftest_marker)"
fi
end "setblock $((AX + 5)) $((AY + 1)) $AZ rootsclassic:attuned_standing_stone"
# Empty the altar before the next leg.
end "setblock $AX $AY $AZ minecraft:air"
end "setblock $AX $AY $AZ rootsclassic:altar"
ctl wait 3

say "ritual: the grow ritual bone-meals a field and empties the altar and braziers"
place_brazier() { # x z item
    end "setblock $1 $AY $2 rootsclassic:brazier"
    hold "$3" 1
    click_block "$1" $AY "$2" up || fail "cannot put $3 in the brazier at $1,$2"
    ctl wait 2
    hold minecraft:flint_and_steel 1
    click_block "$1" $AY "$2" up || fail "cannot light the brazier at $1,$2"
    ctl wait 2
}
place_brazier $((AX + 1)) $((AZ + 1)) minecraft:wheat
place_brazier $((AX - 1)) $((AZ + 1)) minecraft:beetroot
place_brazier $((AX + 1)) $((AZ - 1)) minecraft:potato
place_brazier $((AX - 1)) $((AZ - 1)) minecraft:carrot
end "fill $((AX - 12)) 119 $((AZ - 4)) $((AX - 4)) 119 $((AZ + 4)) minecraft:farmland[moisture=7]"
end "fill $((AX - 12)) 120 $((AZ - 4)) $((AX - 4)) 120 $((AZ + 4)) minecraft:wheat[age=0]"
ctl wait 5
grown() { # how many of the field's wheat are above age 0
    local x z n=0 state
    for x in $(seq $((AX - 12)) $((AX - 4))); do
        for z in $(seq $((AZ - 4)) $((AZ + 4))); do
            state=$(block_state "$x" 120 "$z")
            case "$state" in
                *wheat*"age=0"*) ;;
                *wheat*) n=$((n + 1)) ;;
            esac
        done
    done
    echo $n
}
before=$(grown)
altar_insert minecraft:redstone
altar_insert minecraft:bone_meal
altar_insert rootsclassic:verdant_sprig
altar_start
ctl wait 230
after=$(grown)
echo "field before $before, after $after"
[ "$after" -gt "$before" ] || fail "the grow ritual grew none of the field ($before -> $after)"
altar_data | grep -q 'count:' && fail "the grow ritual kept the altar's items: $(altar_data)"
for spot in "$((AX + 1)) $((AZ + 1))" "$((AX - 1)) $((AZ + 1))" "$((AX + 1)) $((AZ - 1))" "$((AX - 1)) $((AZ - 1))"; do
    set -- $spot
    block_data "$1" $AY "$2" | grep -q 'count:' && fail "the brazier at $1,$2 kept its incense"
done
echo "grow PASS: $((after - before)) wheat grew, the altar and the braziers are empty"

say "ritual: the summoning ritual calls a chicken to the altar"
before=$(mobs_of minecraft:chicken)
altar_insert minecraft:chicken
altar_insert minecraft:feather
altar_insert minecraft:bone
# The grow ritual's braziers are still burning and empty: they must not block
# the start (the jar reads the held incense only). The summon's two incenses
# go into two more braziers.
place_brazier $((AX + 1)) $((AZ + 1)) minecraft:wheat_seeds
place_brazier $((AX - 1)) $((AZ + 1)) minecraft:nether_wart
altar_start
ctl wait 230
after=$(await_mobs minecraft:chicken $((before + 1)))
echo "chickens before $before, after $after"
[ "$((after - before))" = 1 ] \
    || fail "the summoning ritual spawned $((after - before)) chickens, expected 1"
altar_data | grep -q 'count:' && fail "the summoning ritual kept the altar's items: $(altar_data)"
if [ -n "${SHOT_DIR:-}" ]; then
    cid=$(ctl entities 10 minecraft:chicken | jq -r '.entities[0].id // empty')
    if [ -n "$cid" ]; then ctl look-at entity "$cid" >/dev/null 2>&1 || true; fi
    ctl wait 4
    ctl screenshot "$SHOT_DIR/summoned-chicken.png" >/dev/null 2>&1 || true
fi
if [ "$SELFTEST" = summon ]; then
    [ "$((after - before))" != 1 ] || fail "SELFTEST: the summoning ritual summoned a chicken (the count check is alive) $(selftest_marker)"
fi
echo "summon PASS: one chicken at the altar, the altar is empty"

say "summon control: wrong ingredients summon nothing and keep the items"
# The summoned chicken wanders, and the control counts chickens in a 10-block
# radius: one that walked away reads as -1 (measured). Clear it first.
end "kill @e[type=chicken]" >/dev/null 2>&1 || true
ctl wait 5
altar_insert minecraft:glass
altar_insert minecraft:glass
altar_insert minecraft:glass
before=$(mobs_of minecraft:chicken)
altar_start
ctl wait 230
after=$(mobs_of minecraft:chicken)
[ "$after" = "$before" ] || fail "the wrong-ingredient altar summoned $((after - before)) chickens"
altar_data | grep -q 'count:' || fail "the control altar lost its items: $(altar_data)"
echo "wrong-ingredient control PASS: nothing summoned, the items kept"

# ---- slice 7: the rain rituals (cause_rain, banish_rain) --------------------
weather_raining() { ctl state | jq -r '.weather.raining'; }
# The state's weather is the client's copy of the server's flags, and the pin
# re-derives `raining` from the fading rain level (game_event(7) sets
# `raining = param > 0.0`), so a read right after a ritual can still show the
# old value until the ~100-tick fade ends. Read bounded until it reaches WANT.
await_weather() { # want
    local i got
    for i in $(seq 1 15); do
        got=$(weather_raining)
        [ "$got" = "$1" ] && break
        ctl wait 20 >/dev/null
    done
    echo "$got"
}

# The summon control leaves its three glass in the altar; the rain legs start
# from an empty one.
end "setblock $AX $AY $AZ minecraft:air"
end "setblock $AX $AY $AZ rootsclassic:altar"
ctl wait 3

# Probe first: the weather read must follow a plain /weather both ways before a
# ritual's write is judged.
ctl command "weather rain" >/dev/null
ctl wait 20
echo "probe: after /weather rain: $(weather_raining)"
ctl command "weather clear" >/dev/null
echo "probe: after /weather clear (bounded): $(await_weather false)"

say "ritual: cause_rain starts the rain with its one incense"
ctl command "weather clear" >/dev/null
ctl wait 2
before=$(weather_raining)
altar_insert minecraft:lily_pad
place_brazier $((AX + 1)) $((AZ + 1)) minecraft:vine
altar_start
ctl wait 230
after=$(await_weather true)
echo "raining before $before, after $after"
[ "$before" = false ] || fail "cause_rain: it was already raining ($before)"
[ "$after" = true ] || fail "cause_rain did not start the rain (raining $before -> $after)"
altar_data | grep -q 'count:' && fail "cause_rain kept the altar's items: $(altar_data)"
if [ "$SELFTEST" = rain ]; then
    [ "$after" = "$before" ] || fail "SELFTEST: the rain ritual changed the weather (the check is alive) $(selftest_marker)"
fi
echo "cause_rain PASS: raining $before -> $after, the altar is empty"
for spot in "$((AX + 1)) $((AZ + 1))" "$((AX - 1)) $((AZ + 1))"; do
    set -- $spot
    echo "brazier at $1,$2 after cause_rain: $(block_data "$1" $AY "$2")"
done

say "ritual: banish_rain stops it again with its two incenses"
before=$(weather_raining)
altar_insert minecraft:wheat
place_brazier $((AX + 1)) $((AZ + 1)) minecraft:vine
place_brazier $((AX - 1)) $((AZ + 1)) rootsclassic:old_root
altar_start
echo "altar after the banish start: $(altar_data)"
ctl wait 210
echo "altar after the banish wait: $(altar_data)"
after=$(await_weather false)
echo "raining before $before, after $after"
[ "$before" = true ] || fail "banish_rain: it was not raining ($before)"
[ "$after" = false ] || fail "banish_rain did not stop the rain (raining $before -> $after)"
altar_data | grep -q 'count:' && fail "banish_rain kept the altar's items: $(altar_data)"
echo "banish_rain PASS: raining $before -> $after, the altar is empty"

say "rain control: without its incense the ritual starts nothing and keeps the items"
altar_insert minecraft:lily_pad
before=$(weather_raining)
altar_start
ctl wait 10
after=$(weather_raining)
[ "$after" = "$before" ] || fail "the incense-less altar changed the weather $before -> $after"
altar_data | grep -q 'count:' || fail "the control altar lost its items: $(altar_data)"
# A started ritual would still show its items after 10 ticks, so the real
# "nothing started" assertion is the altar's own ritual field.
altar_data | grep -q 'ritual: ""' || fail "the control altar started a ritual: $(altar_data)"
echo "rain control PASS: nothing started, the weather kept, the items kept"
end "setblock $AX $AY $AZ minecraft:air"
end "setblock $AX $AY $AZ rootsclassic:altar"
ctl wait 3

# ---- slice 8: the sacrifice ritual -------------------------------------------
say "ritual: the sacrifice ritual hurts a cow and drops a seed"
cow_health() { ctl entities 10 minecraft:cow | jq -r '[.entities[].health] | first // "gone"'; }
seed_ids='^minecraft:(wheat_seeds|pumpkin_seeds|melon_seeds|sugar_cane|vine|poppy|blue_orchid|allium|azure_bluet|red_tulip|orange_tulip|white_tulip|pink_tulip|lily_pad)$'
seeds_near() { ctl entities 10 item | jq -r --arg re "$seed_ids" '[.entities[]? | select(.item.item | test($re))] | length'; }
# A dropped seed can be picked up before it is read (the drop lands beside the
# player who inserted the altar's items): count the inventory too, as a delta
# over the baseline taken before the ritual - the same drop/pickup hand-off the
# herb legs fixed with have_item/await_have.
seed_inv() { ctl inventory | jq -r --arg re "$seed_ids" '[.counts | to_entries[] | select(.key | test($re)) | .value] | add // 0'; }
await_seeds() { # want [baseline]
    local i got base=${2:-0}
    for i in $(seq 1 20); do
        got=$(( $(seeds_near) + $(seed_inv) - base ))
        [ "$got" -ge "$1" ] && break
        ctl wait 5 >/dev/null
    done
    echo "$got"
}
# The sacrifice recipe is level 2: the attuned ring must stand again.
set_stones 2
end "kill @e[type=!player]" >/dev/null 2>&1 || true
ctl wait 2
# The cow goes off the player's click ray (a cow on it made the altar insert
# hit the cow, measured hosted) and is NoAI so it cannot walk out of the box.
end "setblock $((AX - 1)) $((AY - 1)) $((AZ - 1)) minecraft:stone"
end "summon cow $((AX - 1)).5 $AY $((AZ - 1)).5 {NoAI:1b}"
ctl wait 5
cow_before=$(cow_health)
echo "cow health before: $cow_before"
is_gt "$cow_before" 9.9 || fail "the cow's health reads $cow_before, not 10"
altar_insert minecraft:flint
altar_insert minecraft:iron_sword
altar_insert minecraft:bone
# Control first, on the same cow: no incense means no ritual, so nothing is
# hurt and nothing drops.
altar_start
ctl wait 10
[ "$(cow_health)" = "$cow_before" ] || fail "the incense-less altar hurt the cow ($cow_before -> $(cow_health))"
altar_data | grep -q 'count:' || fail "the control altar lost its items: $(altar_data)"
# A fresh altar's saved data has no ritual/progress keys at all (they appear
# only once a ritual runs); a started ritual writes progress every tick.
altar_data | grep -q 'progress:' && fail "the control altar started a ritual: $(altar_data)"
[ "$(seeds_near)" = 0 ] || fail "the control altar dropped a seed"
echo "sacrifice control PASS: nothing started, the cow untouched, no drop, the items kept"
place_brazier $((AX + 1)) $((AZ + 1)) minecraft:blaze_powder
place_brazier $((AX - 1)) $((AZ + 1)) rootsclassic:dark_oak_bark
seed_base=$(seed_inv)
altar_start
ctl wait 230
cow_after=$(cow_health)
seeds_after=$(await_seeds 1 "$seed_base")
echo "cow health after: $cow_after; seeds: $seeds_after"
[ "$seeds_after" = 1 ] || fail "the sacrifice ritual dropped $seeds_after seeds, expected 1"
if [ "$cow_after" != "gone" ] && is_gt "$cow_after" 0.1; then
    fail "the sacrifice left the cow at $cow_after health"
fi
altar_data | grep -q 'count:' && fail "the sacrifice ritual kept the altar's items: $(altar_data)"
if [ -n "${SHOT_DIR:-}" ]; then
    ctl screenshot "$SHOT_DIR/sacrifice.png" >/dev/null 2>&1 || true
fi
if [ "$SELFTEST" = sacrifice ]; then
    [ "$seeds_after" != 1 ] || fail "SELFTEST: the sacrifice ritual dropped a seed (the check is alive) $(selftest_marker)"
fi
echo "sacrifice PASS: the cow was hurt to $cow_after, one seed dropped, the altar is empty"
end "kill @e[type=!player]" >/dev/null 2>&1 || true
end "setblock $AX $AY $AZ minecraft:air"
end "setblock $AX $AY $AZ rootsclassic:altar"
ctl wait 3

say "standing stone: the healer gives a nearby pig regeneration"
HX=$((AX - 8)); HZ=$((AZ - 8))
end "setblock $HX $((AY - 1)) $HZ minecraft:stone"
end "setblock $HX $AY $HZ rootsclassic:healer_standing_stone"
end "summon pig $HX.5 $AY $HZ.5"
ctl wait 45
pig_effects=$(ctl command "data get entity @e[type=pig,limit=1] active_effects" | jq -r '.chat[0] // ""')
echo "pig: $pig_effects"
case "$pig_effects" in
    *regeneration*) ;;
    *) fail "the healer gave the pig no regeneration: $pig_effects" ;;
esac
end "kill @e[type=pig]" >/dev/null 2>&1 || true
echo "healer PASS: regeneration on the pig"
end "kill @e[type=item]" >/dev/null 2>&1 || true

# ---- slice 9: the life drain ritual ------------------------------------------
say "ritual: life drain hurts a zombie in its box and heals the player"
zombie_health() { # near|far, by distance from the player at the altar
    ctl entities 40 minecraft:zombie | jq -r --arg w "$1" \
        '[.entities[] | select(if $w == "near" then .distance < 15 else .distance > 25 end) | .health] | first // "gone"'
}
player_health() { health; }
# The healer stone from the leg above keeps regenerating whatever stands near it.
end "setblock $HX $AY $HZ minecraft:air" >/dev/null 2>&1 || true
# NoAI zombies stay where they are put; monsters do not survive a peaceful level.
end "difficulty hard"
end "kill @e[type=!player]" >/dev/null 2>&1 || true
ctl wait 2
end "summon zombie $((AX + 5)).5 $AY $((AZ + 5)).5 {NoAI:1b,attributes:[{id:\"minecraft:armor\",base:0d}]}"
end "setblock $AX $((AY - 1)) $((AZ + 30)) minecraft:stone"
end "summon zombie $AX.5 $AY $((AZ + 30)).5 {NoAI:1b}"
ctl wait 5
# Stand at the altar: the health reads below are measured from the player.
goto_spot "$((AX + 2)).5" "$AY" "$((AZ + 2)).5"
ctl wait 3
near_before=$(zombie_health near)
far_before=$(zombie_health far)
echo "zombies before: near $near_before, far $far_before"
is_gt "$near_before" 19.9 || fail "the near zombie reads $near_before, not 20"
is_gt "$far_before" 19.9 || fail "the far zombie reads $far_before, not 20"
# A deliberate hurt, so the ritual's heal is visible. A creative player is
# invulnerable, so the hurt runs in survival, as the poultice legs do.
ctl command "effect clear @s" >/dev/null
ctl command "gamemode survival @s" >/dev/null
ctl command "damage @s 10 minecraft:generic" >/dev/null 2>&1 || fail "cannot hurt the player"
ctl wait 2
player_before=$(player_health)
echo "player health before: $player_before"
is_gt "$player_before" 19.9 && fail "the deliberate hurt did not land: $player_before"
ctl command "gamemode creative @s" >/dev/null
altar_insert minecraft:blaze_powder
altar_insert minecraft:bone
place_brazier $((AX + 1)) $((AZ + 1)) minecraft:wooden_sword
place_brazier $((AX - 1)) $((AZ + 1)) minecraft:wooden_axe
place_brazier $((AX + 1)) $((AZ - 1)) rootsclassic:dark_oak_bark
place_brazier $((AX - 1)) $((AZ - 1)) rootsclassic:birch_bark
altar_start
ctl wait 230
near_after=$(zombie_health near)
far_after=$(zombie_health far)
player_after=$(player_health)
echo "zombies after: near $near_after, far $far_after; player $player_before -> $player_after"
diff_is "$near_before" "$near_after" -9 || fail "the near zombie lost $(awk -v a="$near_before" -v b="$near_after" 'BEGIN { print a - b }'), expected 9"
diff_is "$far_before" "$far_after" 0 || fail "the far zombie changed ($far_before -> $far_after)"
diff_is "$player_before" "$player_after" 3.6 || fail "the player healed $(awk -v a="$player_before" -v b="$player_after" 'BEGIN { print b - a }'), expected 3.6"
altar_data | grep -q 'count:' && fail "the life drain kept the altar's items: $(altar_data)"
if [ -n "${SHOT_DIR:-}" ]; then
    ctl screenshot "$SHOT_DIR/life-drain.png" >/dev/null 2>&1 || true
fi
if [ "$SELFTEST" = life_drain ]; then
    diff_is "$near_before" "$near_after" -9 && fail "SELFTEST: the life drain hurt the zombie (the check is alive) $(selftest_marker)"
fi
echo "life drain PASS: near zombie $near_before -> $near_after, far zombie $far_after, player $player_before -> $player_after"

say "life drain control: wrong ingredients start nothing and keep the items"
place_brazier $((AX + 1)) $((AZ + 1)) minecraft:wooden_sword
place_brazier $((AX - 1)) $((AZ + 1)) minecraft:wooden_axe
place_brazier $((AX + 1)) $((AZ - 1)) rootsclassic:dark_oak_bark
place_brazier $((AX - 1)) $((AZ - 1)) rootsclassic:birch_bark
altar_insert minecraft:blaze_powder
altar_insert minecraft:stone
near_control=$(zombie_health near)
player_control=$(player_health)
altar_start
ctl wait 230
[ "$(zombie_health near)" = "$near_control" ] || fail "the wrong-ingredient altar changed the near zombie"
[ "$(player_health)" = "$player_control" ] || fail "the wrong-ingredient altar healed the player"
altar_data | grep -q 'count:' || fail "the control altar lost its items: $(altar_data)"
echo "life drain control PASS: nothing drained, nothing healed, the items kept"
end "kill @e[type=!player]" >/dev/null 2>&1 || true
end "difficulty peaceful"
end "setblock $AX $AY $AZ minecraft:air"
end "setblock $AX $AY $AZ rootsclassic:altar"
revive
ctl wait 3

# ---- slice 10: the time shift ritual ----------------------------------------
say "ritual: time shift moves the shared day clock with its clock incense"
# `/time query time` reads the default clock of the level the command runs in:
# the End has its own fixed clock (minecraft:the_end), the day clock every
# level shares is the Overworld's (minecraft:overworld). Both reads go through
# `execute in`, and the last integer of the reply is the clock's total.
clock_time() { # dimension
    local reply value
    reply=$(ctl command "execute in $1 run time query time" | jq -r '.chat[0] // ""')
    value=$(printf '%s' "$reply" | grep -oE '[0-9]+' | tail -1)
    [ -n "$value" ] || fail "cannot read the clock of $1 (reply: $reply)"
    echo "$value"
}
overworld_clock() { clock_time minecraft:overworld; }
end_clock() { clock_time minecraft:the_end; }
# The braziers still hold the life-drain control's four incenses; a time
# shift refuses a non-clock incense, so clear them.
for spot in "$((AX + 1)) $((AZ + 1))" "$((AX - 1)) $((AZ + 1))" "$((AX + 1)) $((AZ - 1))" "$((AX - 1)) $((AZ - 1))"; do
    set -- $spot
    end "setblock $1 $AY $2 minecraft:air"
done
ctl wait 3
# Probe first: the two clocks are separate. A 500-tick jump of the shared
# clock shows in the Overworld read and must not move the End's own clock
# (which still ticks with the world, a few ticks per command).
shared_probe=$(overworld_clock)
end_probe=$(end_clock)
at minecraft:overworld "time add 500"
shared_probe_after=$(overworld_clock)
end_probe_after=$(end_clock)
echo "probe clocks: shared $shared_probe -> $shared_probe_after, end $end_probe -> $end_probe_after"
[ "$((shared_probe_after - shared_probe))" -ge 500 ] \
    || fail "the shared clock moved by $((shared_probe_after - shared_probe)), expected at least 500"
[ "$((end_probe_after - end_probe))" -lt 100 ] \
    || fail "the End's clock moved by $((end_probe_after - end_probe)) with the shared one's 500 jump: the reads are not separate clocks"
# Known bases for both clocks, so neither a 24,000 wrap nor a fixed value can
# hide a shift.
at minecraft:overworld "time set 1000"
at minecraft:the_end "time set 20000"
shared_before=$(overworld_clock)
end_before=$(end_clock)
altar_insert minecraft:clock
altar_insert minecraft:iron_ingot
place_brazier $((AX + 1)) $((AZ + 1)) minecraft:clock
ctl wait 2
altar_start
ctl wait 230
shared_after=$(overworld_clock)
end_after=$(end_clock)
shared_delta=$((shared_after - shared_before))
end_delta=$((end_after - end_before))
echo "clocks after the ritual: shared $shared_before -> $shared_after (+$shared_delta), end $end_before -> $end_after (+$end_delta)"
{ [ "$shared_delta" -ge 1000 ] && [ "$shared_delta" -le 2000 ]; } \
    || fail "the time shift moved the shared clock by $shared_delta, expected 1000 plus the ritual's ticks (1000..2000)"
{ [ "$end_delta" -ge 0 ] && [ "$end_delta" -le 500 ]; } \
    || fail "the time shift moved the End's own clock by $end_delta; it ticks with the world but must not take the 1000 shift, the shared day clock is the target"
altar_data | grep -q 'count:' && fail "the time shift kept the altar's items: $(altar_data)"
if [ -n "${SHOT_DIR:-}" ]; then
    ctl look-at block $AX $AY $AZ up >/dev/null 2>&1 || true
    ctl wait 3 >/dev/null
    ctl screenshot "$SHOT_DIR/time-shift.png" >/dev/null 2>&1 || true
fi
if [ "$SELFTEST" = time_shift ]; then
    [ "$shared_delta" -ge 1000 ] \
        && fail "SELFTEST: the time shift moved the shared day clock (the check is alive) $(selftest_marker)"
fi
echo "time shift PASS: shared clock +$shared_delta, the End's own clock only ticked (+$end_delta)"

say "time shift control: a wrong ingredient starts nothing and keeps the clock"
place_brazier $((AX + 1)) $((AZ + 1)) minecraft:clock
altar_insert minecraft:clock
altar_insert minecraft:stone
shared_control=$(overworld_clock)
altar_start
ctl wait 10
shared_control_after=$(overworld_clock)
echo "control clock: $shared_control -> $shared_control_after"
[ "$((shared_control_after - shared_control))" -lt 100 ] \
    || fail "the wrong-ingredient altar moved the shared clock by $((shared_control_after - shared_control))"
altar_data | grep -q 'count:' || fail "the control altar lost its items: $(altar_data)"
altar_data | grep -q 'ritual: ""' || fail "the control altar started a ritual: $(altar_data)"
echo "time shift control PASS: nothing started, the clock kept, the items kept"
end "setblock $AX $AY $AZ minecraft:air"
end "setblock $AX $AY $AZ rootsclassic:altar"
ctl wait 3

# ---- slice 11: the brazier's empty-hand clicks --------------------------------
# The jar's four empty-hand branches (`BrazierBlockEntity.activate`): a burning
# brazier ignores a plain click and goes out on a sneak click (the incense
# stays); an unlit one keeps its incense on a sneak click (the jar only shows
# its name) and gives it back on a plain one. Outside the altar's 9x9, so no
# ritual sees this brazier.
BX=$((AX + 8)); BZ=$((AZ + 8))
brazier_data() { block_data $BX $AY $BZ; }
has_incense() { brazier_data | grep -q 'count:'; }
is_burning() { brazier_data | grep -q 'burning: 1b' && echo true || echo false; }
say "brazier: the empty-hand clicks (inspect, put out, take back)"
end "setblock $BX $AY $BZ rootsclassic:brazier"
ctl wait 3
goto_spot "$((BX + 2)).5" "$AY" "$((BZ + 2)).5"
ctl command "gamemode creative @s" >/dev/null
end "kill @e[type=item]" >/dev/null 2>&1 || true
hold minecraft:wheat 1
click_block $BX $AY $BZ up || fail "cannot put the incense in the brazier"
ctl wait 3
has_incense || fail "the brazier did not take the incense: $(brazier_data)"
hold minecraft:flint_and_steel 1
click_block $BX $AY $BZ up || fail "cannot light the brazier"
ctl wait 3
[ "$(is_burning)" = true ] || fail "the brazier did not light: $(brazier_data)"
echo "brazier lit: $(brazier_data)"
# A plain empty-hand click on a burning brazier changes nothing (the jar's PASS).
ctl command "clear @s" >/dev/null
ctl wait 2
click_block $BX $AY $BZ up || fail "cannot click the burning brazier"
ctl wait 3
[ "$(is_burning)" = true ] || fail "a plain click on a burning brazier changed it: $(brazier_data)"
has_incense || fail "a plain click on a burning brazier took its incense: $(brazier_data)"
echo "brazier burning-click PASS: nothing changed"
# A sneak click puts it out and keeps the incense.
sneak_click $BX $AY $BZ up || fail "cannot sneak-click the burning brazier"
ctl wait 3
[ "$(is_burning)" = false ] || fail "the sneak click did not put it out: $(brazier_data)"
has_incense || fail "putting it out dropped the incense: $(brazier_data)"
echo "brazier put-out PASS: burning 0, the incense kept"
if [ "$SELFTEST" = brazier ]; then
    [ "$(is_burning)" = false ] && fail "SELFTEST: the sneak click put the brazier out (the check is alive) $(selftest_marker)"
fi
# The unlit brazier keeps its incense on a sneak click (the jar shows its name).
sneak_click $BX $AY $BZ up || fail "cannot sneak-click the unlit brazier"
ctl wait 3
has_incense || fail "a sneak click on an unlit brazier dropped its incense (the jar only shows its name)"
echo "brazier inspect PASS: the unlit brazier kept its incense"
# A plain click takes it back: the slot empties and the player picks it up.
before=$(count_of minecraft:wheat)
click_block $BX $AY $BZ up || fail "cannot take the incense back"
ctl wait 3
has_incense && fail "the take-back kept the incense: $(brazier_data)"
echo "brazier after the take-back: $(brazier_data)"
# The incense drops at the brazier's centre, inside its collision: remove the
# brazier so the player can stand where the item is (the bark-knife pattern).
end "setblock $BX $AY $BZ minecraft:air"
ctl wait 2
pickup minecraft:wheat $BX $AY $BZ
after=$(count_of minecraft:wheat)
[ "$after" -gt "$before" ] || fail "the taken-back incense reached no inventory ($before -> $after)"
echo "brazier take-back PASS: the brazier lost its incense, the inventory gained it ($before -> $after)"

ctl command "gamemode creative @s" >/dev/null

# ---- slice 12: the staff, the mana and the imbuer -----------------------------
# The staff carries its spell and its uses in `minecraft:custom_data` (the
# mortar's powder shape); the player's mana is the typed attachment
# `horizon:attachments` / `rootsclassic` / `mana`. The live attachment map is
# not part of `/data get entity` (the saved player compound is), so the mana
# value is read after the relaunch; the in-session proof is behavioural: a
# cast hurts, spends a use and (once empty) stops doing both, and it works
# again after the mana regenerates.
PX=40; PY=120; PZ=30
staff_uses_now() {
    local reply segment
    # A scalar `/data get` answers "<player> has the following entity data: <value>".
    reply=$(data_get 'SelectedItem.components."minecraft:custom_data"."rootsclassic:staff_uses".uses')
    reply=$(echo "$reply" | sed -n 's/.*data: \([0-9][0-9]*\).*/\1/p')
    if [ -n "$reply" ]; then
        echo "$reply"
        return
    fi
    # The saved SNBT sorts keys: `{max_uses: N, uses: M}` - take the non-`max` one.
    segment=$(data_get SelectedItem | grep -o 'staff_uses": {[^}]*}' | head -1)
    echo "$segment" | sed -n 's/.*[^x]uses: \([0-9]*\).*/\1/p'
}
give_staff() { # uses [potency] [effect]
    # `hold` verifies the hand by the item string, which a stack with components never
    # prints back; place it by command and verify the id, as the damaged knife does.
    local effect=${3:-rootsclassic:allium}
    ctl command "clear @s" >/dev/null
    ctl command "item replace entity @s hotbar.0 with $MOD:staff[minecraft:custom_data={\"rootsclassic:spell\":{effect:\"$effect\",potency:${2:-0},efficiency:0,size:0},\"rootsclassic:staff_uses\":{uses:$1,max_uses:$1}}]" >/dev/null
    ctl select 1 >/dev/null || fail "cannot select slot 1"
    ctl wait 2 >/dev/null
    case "$(data_get SelectedItem)" in
        *rootsclassic:staff*) ;;
        *) fail "cannot put the staff in the hand: $(data_get SelectedItem)" ;;
    esac
}
say "staff: a cast hurts a cow, spends one use and its mana"
goto_spot "$PX.5" "$PY" "$PZ.5"
end "kill @e[type=minecraft:cow]" >/dev/null 2>&1 || true
end "summon minecraft:cow $PX.5 $PY $((PZ + 4)).5"
ctl wait 5
give_staff 15
uses_before=$(staff_uses_now)
cow_before=$(cow_health)
aim_point "$PX.5" "$((PY + 1))" "$((PZ + 4)).5"
ctl use-item --hold 1 >/dev/null
ctl wait 5
cow_after=$(cow_health)
uses_after=$(staff_uses_now)
echo "staff cast: cow $cow_before -> $cow_after, uses $uses_before -> $uses_after"
diff_is "$cow_before" "$cow_after" -5 \
    || fail "the allium cast did not take 5 health ($cow_before -> $cow_after)"
[ "$uses_after" = "$((uses_before - 1))" ] \
    || fail "the cast took no use ($uses_before -> $uses_after)"
echo "staff cast PASS: cow $cow_before -> $cow_after, one use spent"

say "staff: once the mana is empty, the cast is refused"
end "kill @e[type=minecraft:cow]" >/dev/null 2>&1 || true
# Let the killed cow's death animation finish: a corpse still counts in
# `ctl entities` for ~20 ticks and would be read as the target's health.
ctl wait 25
# A cow that survives every hit and never moves (`NoAI`), so the health is the
# per-cast signal and the aim point stays over it.
end "summon minecraft:cow $PX.5 $PY $((PZ + 4)).5 {NoAI:1b,attributes:[{id:\"minecraft:max_health\",base:1000d}],Health:1000f}"
ctl wait 10
give_staff 100
# The use counter is the immediate cast signal; the health is read bounded
# until it moves, so a server-tick lag is not mistaken for a refused cast.
await_health_change() { # previous
    local prev=$1 now
    for _ in $(seq 1 10); do
        ctl wait 2 >/dev/null
        now=$(cow_health)
        if [ "$now" != "$prev" ]; then
            echo "$now"
            return 0
        fi
    done
    echo "$prev"
}
refused=0
for i in $(seq 1 60); do
    uses_prev=$(staff_uses_now)
    before=$(cow_health)
    # A short hold (past the 12-tick charge) keeps the cycle short: the mana
    # regenerates one per five ticks, so a long cycle would refill what the
    # cast spends and the drain would never end.
    ctl use-item --hold 0.7 >/dev/null
    uses_now=$(staff_uses_now)
    echo "drain $i: uses $uses_prev -> $uses_now (cow $before)"
    if [ "$uses_now" = "$uses_prev" ]; then
        # No use spent: the mana did not cover the spell. The cow must be untouched.
        after=$(await_health_change "$before")
        [ "$after" = "$before" ] \
            || fail "a refused cast still hurt the cow ($before -> $after)"
        refused=1
        break
    fi
    [ "$uses_now" = "$((uses_prev - 1))" ] \
        || fail "a cast spent $((uses_prev - uses_now)) uses, expected 1"
done
[ "$refused" = 1 ] || fail "the staff never ran out of mana (the cow kept losing health)"
echo "staff refusal PASS: the cast stopped (uses $uses_now, cow $before)"
if [ "$SELFTEST" = staff ]; then
    [ "$refused" = 1 ] \
        && fail "SELFTEST: the cast with no mana hurt the cow (the check is alive) $(selftest_marker)"
fi

say "staff: the regenerated mana casts again"
ctl wait 300
end "kill @e[type=minecraft:cow]" >/dev/null 2>&1 || true
ctl wait 25
end "summon minecraft:cow $PX.5 $PY $((PZ + 4)).5 {NoAI:1b}"
ctl wait 10
end "tp @e[type=minecraft:cow] $PX.5 $PY $((PZ + 4)).5" >/dev/null 2>&1 || true
aim_point "$PX.5" "$((PY + 1))" "$((PZ + 4)).5"
before=$(cow_health)
ctl use-item --hold 1 >/dev/null
after=$(await_health_change "$before")
echo "regen cast: $before -> $after (uses $(staff_uses_now))"
[ "$after" != "$before" ] \
    || fail "the staff did not cast after the mana regenerated ($before -> $after)"
echo "staff regen PASS: mana came back and the cast hurt again"

say "staff: the apple turns bad effects into their good ones"
# Fresh scene: one control cow and only the effects this phase gives. The jar's
# apple clears every effect, so the phase starts empty and restores the usual
# resistance afterwards.
ctl command "effect clear @s" >/dev/null
end "kill @e[type=minecraft:cow]" >/dev/null 2>&1 || true
ctl wait 25
end "summon minecraft:cow $PX.5 $PY $((PZ + 4)).5 {NoAI:1b}"
ctl wait 5
end "effect give @e[type=minecraft:cow,limit=1] minecraft:slowness 60 0" >/dev/null
ctl command "effect give @s minecraft:instant_health 1 4" >/dev/null
ctl command "effect give @s minecraft:slowness 60 0" >/dev/null
ctl command "effect give @s minecraft:poison 45 0" >/dev/null
ctl command "effect give @s minecraft:blindness 30 0" >/dev/null
ctl command "effect give @s minecraft:hunger 75 0" >/dev/null
ctl wait 2
effect_field() { # id field
    ctl effects | jq -r --arg id "$1" --arg f "$2" '.effects.active[] | select(.id == $id) | .[$f]' | head -1
}
slowness_before=$(effect_field slowness duration)
poison_before=$(effect_field poison duration)
blindness_before=$(effect_field blindness duration)
hunger_before=$(effect_field hunger duration)
echo "apple before: $(ctl effects | jq -c '[.effects.active[] | {id, duration, amplifier}]')"
give_staff 15 1 rootsclassic:apple
aim_point "$PX.5" "$((PY + 1))" "$((PZ + 4)).5"
ctl use-item --hold 1 >/dev/null
ctl wait 2
echo "apple after: $(ctl effects | jq -c '[.effects.active[] | {id, duration, amplifier}]')"
swapped=0
assert_swapped() { # bad good before
    local bad=$1 good=$2 before=$3 after amp
    [ -n "$before" ] || fail "the $bad effect did not apply before the cast"
    after=$(effect_field "$good" duration)
    amp=$(effect_field "$good" amplifier)
    [ -z "$(effect_field "$bad" duration)" ] \
        || fail "the apple left $bad: $(ctl effects)"
    [ -n "$after" ] || fail "the apple gave no $good: $(ctl effects)"
    [ "$after" -le "$before" ] && [ "$after" -ge "$((before - 200))" ] \
        || fail "the $good lasts $after ticks, not the $bad one's $before"
    echo "apple $bad -> $good: $before -> $after ticks, amplifier $amp"
    swapped=$((swapped + 1))
}
assert_swapped slowness speed "$slowness_before"
assert_swapped poison regeneration "$poison_before"
assert_swapped blindness night_vision "$blindness_before"
assert_swapped hunger saturation "$hunger_before"
[ "$(effect_field speed amplifier)" = 1 ] \
    || fail "the spell's potency did not raise the amplifier: $(ctl effects)"
cow_effects=$(ctl command "data get entity @e[type=minecraft:cow,limit=1] active_effects" | jq -r '.chat[0] // ""')
echo "apple control cow: $cow_effects"
case "$cow_effects" in
    *slowness*) ;;
    *) fail "the apple touched the cow (the control is dead): $cow_effects" ;;
esac
echo "apple PASS: four bad effects became their good ones, potency on the amplifier, the cow untouched"
if [ "$SELFTEST" = apple ]; then
    [ "$swapped" = 4 ] \
        && fail "SELFTEST: the apple swapped the effects (the check is alive) $(selftest_marker)"
fi
revive

say "nether wart: the spell hurts and ignites a cow, the control outside the box is untouched"
# Fresh scene: the apple cast left its cow. A NoAI target stays under the aim
# point and a 1000-health body survives the burn the spell starts; the first
# burn tick (Fire 140 is a multiple of 20) is refused by the hurt cooldown, so
# the health read right after the cast is the spell's 8 alone.
end "kill @e[type=minecraft:cow]" >/dev/null 2>&1 || true
ctl wait 25
end "summon minecraft:cow $PX.5 $PY $((PZ + 4)).5 {NoAI:1b,Tags:[\"rootsclassic_target\"],attributes:[{id:\"minecraft:max_health\",base:1000d}],Health:1000f}"
end "summon minecraft:cow $PX.5 $PY $((PZ - 11)).5 {NoAI:1b,Tags:[\"rootsclassic_control\"]}"
ctl wait 10
# The earlier casts spent mana; one regeneration period refills it.
ctl wait 100
wart_cow() { # near|far
    ctl entities 20 minecraft:cow | jq -r --arg w "$1" \
        '[.entities[] | select(if $w == "near" then .distance < 8 else .distance > 8 end) | .health] | first // "gone"'
}
cow_fire_reply() { # target|control
    local who=rootsclassic_target
    if [ "$1" = control ]; then who=rootsclassic_control; fi
    ctl command "data get entity @e[type=minecraft:cow,tag=$who,limit=1] Fire" \
        | jq -r '.chat[0] // ""'
}
fire_ticks() { echo "$1" | sed -n 's/.*data: \(-\{0,1\}[0-9]*\)s$/\1/p'; }
give_staff 15 1 rootsclassic:nether_wart
aim_point "$PX.5" "$((PY + 1))" "$((PZ + 4)).5"
before=$(wart_cow near)
control_before=$(wart_cow far)
ctl use-item --hold 1 >/dev/null
after=$(wart_cow near)
target_fire_reply=$(cow_fire_reply target)
control_after=$(wart_cow far)
control_fire_reply=$(cow_fire_reply control)
fire=$(fire_ticks "$target_fire_reply")
control_fire=$(fire_ticks "$control_fire_reply")
echo "nether wart cast: target $before -> $after, Fire ${fire:-?} ($target_fire_reply); control $control_before -> $control_after, Fire ${control_fire:-?} ($control_fire_reply)"
diff_is "$before" "$after" -8 \
    || fail "the nether wart cast did not take 8 health ($before -> $after)"
[ -n "$fire" ] || fail "cannot read the target's Fire: $target_fire_reply"
[ "$fire" -gt 0 ] || fail "the nether wart cast ignited nothing (Fire $fire)"
[ "$fire" -le 140 ] && [ "$fire" -ge 100 ] \
    || fail "the target's Fire is $fire ticks, not the ~140 of 7 seconds"
diff_is "$control_before" "$control_after" 0 \
    || fail "the control cow outside the box was hit ($control_before -> $control_after)"
[ -n "$control_fire" ] || fail "cannot read the control's Fire: $control_fire_reply"
[ "$control_fire" = 0 ] || fail "the control cow was ignited (Fire $control_fire)"
echo "nether wart PASS: cow $before -> $after (8), Fire $fire; the control untouched"
if [ "$SELFTEST" = nether_wart ]; then
    [ "$fire" -gt 0 ] \
        && fail "SELFTEST: the nether wart spell ignited the cow (the check is alive) $(selftest_marker)"
fi
ctl command "data merge entity @e[type=minecraft:cow,limit=1,sort=nearest] {Fire:0s}" >/dev/null 2>&1 || true
end "kill @e[type=minecraft:cow]" >/dev/null 2>&1 || true
ctl wait 25

say "dandelion: the spell launches a cow along the look, the control stays at rest"
# Fresh scene: a NoAI target at the aim point and a control outside the box.
# NoAI freezes the mob completely at this pin (no AI, no gravity), so the set
# motion is still there when it is read back.
end "kill @e[type=minecraft:cow]" >/dev/null 2>&1 || true
ctl wait 25
end "summon minecraft:cow $PX.5 $PY $((PZ + 4)).5 {NoAI:1b,Tags:[\"rootsclassic_target\"]}"
end "summon minecraft:cow $PX.5 $PY $((PZ - 11)).5 {NoAI:1b,Tags:[\"rootsclassic_control\"]}"
ctl wait 10
# The earlier casts spent mana; regeneration refills it before the two casts.
ctl wait 100
cow_motion() { # target|control
    local who=rootsclassic_target
    if [ "$1" = control ]; then who=rootsclassic_control; fi
    ctl command "data get entity @e[type=minecraft:cow,tag=$who,limit=1] Motion" | jq -r '.chat[0] // ""'
}
# One component of the "[x, y, z]" reply, by 1-based index.
motion_part() { # reply index
    echo "$1" | sed -n 's/.*\[\([^]]*\)\].*/\1/p' | cut -d, -f "$2" | sed 's/^ //; s/[dDfF]$//'
}
give_staff 15 0 rootsclassic:dandelion
aim_point "$PX.5" "$((PY + 1))" "$((PZ + 4)).5"
before=$(cow_motion target)
control_before=$(cow_motion control)
ctl use-item --hold 1 >/dev/null
after=$(cow_motion target)
control_after=$(cow_motion control)
echo "dandelion cast: target Motion $before -> $after; control $control_before -> $control_after"
awk -v y="$(motion_part "$before" 2)" 'BEGIN { exit !(y == 0) }' \
    || fail "the target cow was already moving: $before"
awk -v y="$(motion_part "$after" 2)" 'BEGIN { exit !(y == 1) }' \
    || fail "the potency-0 dandelion did not lift the cow to 1.0: $after"
awk -v z="$(motion_part "$after" 3)" 'BEGIN { exit !(z > 0.5) }' \
    || fail "the launch did not take the caster's look (z should point at the cow): $after"
awk -v y="$(motion_part "$control_after" 2)" 'BEGIN { exit !(y == 0) }' \
    || fail "the control cow outside the box moved: $control_before -> $control_after"
# Potency 1 raises the lift to 1.5 (1.0 + 0.5).
ctl wait 100
give_staff 15 1 rootsclassic:dandelion
aim_point "$PX.5" "$((PY + 1))" "$((PZ + 4)).5"
ctl use-item --hold 1 >/dev/null
after1=$(cow_motion target)
echo "dandelion potency 1: Motion $after1"
awk -v y="$(motion_part "$after1" 2)" 'BEGIN { exit !(y == 1.5) }' \
    || fail "the potency-1 dandelion did not lift the cow to 1.5: $after1"
echo "dandelion PASS: cow lifted 1.0 then 1.5 along the look, the control untouched"
if [ "$SELFTEST" = dandelion ]; then
    awk -v y="$(motion_part "$after" 2)" 'BEGIN { exit !(y != 0) }' \
        && fail "SELFTEST: the dandelion launched the cow (the check is alive) $(selftest_marker)"
fi
end "kill @e[type=minecraft:cow]" >/dev/null 2>&1 || true
ctl wait 25

say "chorus: the spell moves the caster along the look"
# `ComponentChorus.doEffect` is caster-only: the player is moved to
# `pos + look * (8.0 + 8.0 * potency)` and nothing else is touched. A level aim
# (yaw 0, pitch 0 is look +z; yaw 180 is -z) makes the move exactly 8 or 16 on z
# and leaves y alone; -z keeps both landings on the arena floor.
pos_part() { echo "$1" | jq -r ".[$2]"; }
chorus_delta() { # before after axis
    awk -v a="$(pos_part "$1" "$3")" -v b="$(pos_part "$2" "$3")" 'BEGIN { printf "%.4f", b - a }'
}
goto_spot "$PX.5" "$PY" "$PZ.5"
ctl command "gamemode creative @s" >/dev/null
ctl command "effect clear @s" >/dev/null 2>&1 || true
ctl look 180 0 >/dev/null
ctl wait 5
# The staff legs drained the mana; it regenerates one per five ticks.
ctl wait 100
give_staff 15 0 rootsclassic:chorus
before=$(pos)
ctl use-item --hold 1 >/dev/null
ctl wait 5
after=$(pos)
dx=$(chorus_delta "$before" "$after" 0)
dy=$(chorus_delta "$before" "$after" 1)
dz=$(chorus_delta "$before" "$after" 2)
echo "chorus cast: position $before -> $after (dx $dx, dy $dy, dz $dz)"
awk -v d="$dz" 'BEGIN { exit !(d > -8.5 && d < -7.5) }' \
    || fail "the potency-0 chorus did not move the caster 8 along the look: dz $dz"
awk -v d="$dx" 'BEGIN { exit !(d > -0.5 && d < 0.5) }' \
    || fail "the chorus drifted off the look's x: dx $dx"
awk -v d="$dy" 'BEGIN { exit !(d > -0.5 && d < 0.5) }' \
    || fail "the chorus changed the caster's y on a level aim: dy $dy"
# Potency 1 moves twice as far (16), from the same spot.
goto_spot "$PX.5" "$PY" "$PZ.5"
ctl look 180 0 >/dev/null
ctl wait 5
ctl wait 100
give_staff 15 1 rootsclassic:chorus
before1=$(pos)
ctl use-item --hold 1 >/dev/null
ctl wait 5
after1=$(pos)
dz1=$(chorus_delta "$before1" "$after1" 2)
echo "chorus potency 1: position $before1 -> $after1 (dz $dz1)"
awk -v d="$dz1" 'BEGIN { exit !(d > -16.5 && d < -15.5) }' \
    || fail "the potency-1 chorus did not move the caster 16 along the look: dz $dz1"
echo "chorus PASS: moved $dz then $dz1 along the look, y kept"
if [ -n "${SHOT_DIR:-}" ]; then
    mkdir -p "$SHOT_DIR"
    ctl screenshot "$SHOT_DIR/chorus.png" >/dev/null 2>&1 || true
fi
if [ "$SELFTEST" = chorus ]; then
    awk -v d="$dz" 'BEGIN { d = (d < 0 ? -d : d); exit !(d > 4) }' \
        && fail "SELFTEST: the chorus staff moved the caster (the check is alive) $(selftest_marker)"
fi
ctl wait 25

say "peony: ten flowers around the caster heal 5; with none, potency 1 heals 2"
# `ComponentPeony`: the flowers in the 10x10x3 box around the caster decide the
# heal (`count / 2 + 2 * potency`, integer division). The window is emptied
# first so the count is exactly what this leg places, and each poppy stands on
# dirt so it survives its block update.
goto_spot "$PX.5" "$PY" "$PZ.5"
ctl command "gamemode creative @s" >/dev/null
ctl command "effect clear @s" >/dev/null 2>&1 || true
peony_window_clear() {
    end "fill $((PX - 5)) $PY $((PZ - 5)) $((PX + 4)) $((PY + 1)) $((PZ + 4)) minecraft:air"
}
peony_window_clear
for i in $(seq 0 4); do
    for j in $(seq 0 1); do
        end "setblock $((PX - 4 + i)) $((PY - 1)) $((PZ - 3 + j)) minecraft:dirt"
        end "setblock $((PX - 4 + i)) $PY $((PZ - 3 + j)) minecraft:poppy"
    done
done
ctl wait 5
peony_wound() { # damage
    # The wound must land in survival (a creative player is invulnerable) and
    # with no effects (resistance would shave it); natural regeneration is off.
    ctl command "gamemode survival @s" >/dev/null
    ctl command "effect clear @s" >/dev/null 2>&1 || true
    ctl command "damage @s $1 generic" >/dev/null
    ctl wait 4
    ctl command "gamemode creative @s" >/dev/null
    ctl wait 2
}
peony_wound 6
ctl wait 100
give_staff 15 0 rootsclassic:peony
peony_before=$(health)
ctl use-item --hold 1 >/dev/null
ctl wait 5
peony_after=$(health)
echo "peony cast: $peony_before -> $peony_after (10 flowers, potency 0)"
diff_is "$peony_before" "$peony_after" 5 \
    || fail "the peony healed $peony_before -> $peony_after, expected exactly +5 from ten flowers"
if [ "$SELFTEST" = peony ]; then
    diff_is "$peony_before" "$peony_after" 5 \
        && fail "SELFTEST: the peony healed the caster (the check is alive) $(selftest_marker)"
fi
# No flowers: only the potency's own 2 * potency remains.
peony_window_clear
ctl wait 100
peony_wound 4
give_staff 15 1 rootsclassic:peony
peony_before1=$(health)
ctl use-item --hold 1 >/dev/null
ctl wait 5
peony_after1=$(health)
echo "peony cast: $peony_before1 -> $peony_after1 (no flowers, potency 1)"
diff_is "$peony_before1" "$peony_after1" 2 \
    || fail "the peony with no flowers healed $peony_before1 -> $peony_after1, expected exactly +2 at potency 1"
echo "peony PASS: ten flowers healed 5, no flowers at potency 1 healed 2"
if [ -n "${SHOT_DIR:-}" ]; then
    mkdir -p "$SHOT_DIR"
    ctl screenshot "$SHOT_DIR/peony.png" >/dev/null 2>&1 || true
fi
ctl wait 25

say "lilac: the aimed nether wart and its four neighbours grow one age"
# `ComponentLilac.doEffect`: the ray reaches `4 + 2 * size` blocks and
# `growBlockSafe` grows the aimed block and its E/W/N/S neighbours on
# `nextInt(5 - potency) < 2` (guaranteed at potency 3). The player stands in the
# cross's centre looking straight down, so the ray hits the aimed wart and no
# neighbour lies on its path.
goto_spot "${PX}.5" "$PY" "${PZ}.5"
ctl command "gamemode creative @s" >/dev/null
ctl command "effect clear @s" >/dev/null 2>&1 || true
lilac_spots="0 0|1 0|-1 0|0 -1|0 1|2 0"
lilac_place() { # dx dz block
    end "setblock $((PX + $1)) $((PY - 1)) $((PZ + $2)) minecraft:soul_sand"
    end "setblock $((PX + $1)) $PY $((PZ + $2)) $3"
}
lilac_clear() {
    local off dx dz
    local IFS='|'
    for off in $lilac_spots; do
        IFS=' ' read -r dx dz <<< "$off"
        end "setblock $((PX + dx)) $((PY - 1)) $((PZ + dz)) minecraft:stone"
        end "setblock $((PX + dx)) $PY $((PZ + dz)) minecraft:air"
        end "setblock $((PX + dx)) $((PY + 1)) $((PZ + dz)) minecraft:air"
    done
}
lilac_clear
for off in "0 0" "1 0" "-1 0" "0 -1" "0 1" "2 0"; do
    lilac_place $off 'minecraft:nether_wart[age=0]'
done
ctl wait 5
aim_point "${PX}.5" "${PY}.5" "${PZ}.5"
ctl wait 100
give_staff 15 3 rootsclassic:lilac
wart_before=$(block_state $PX $PY $PZ)
ctl use-item --hold 1 >/dev/null
ctl wait 5
wart_after=$(block_state $PX $PY $PZ)
echo "lilac cast: aimed wart $wart_before -> $wart_after"
case "$wart_after" in
    *'minecraft:nether_wart[age=1]'*) ;;
    *) fail "the lilac did not grow the aimed nether wart: $wart_after" ;;
esac
for off in "1 0" "-1 0" "0 -1" "0 1"; do
    set -- $off
    state=$(block_state $((PX + $1)) $PY $((PZ + $2)))
    echo "lilac neighbour at $1,$2: $state"
    case "$state" in
        *'minecraft:nether_wart[age=1]'*) ;;
        *) fail "the lilac did not grow the neighbour at $1,$2: $state" ;;
    esac
done
control=$(block_state $((PX + 2)) $PY $PZ)
echo "lilac control at +2: $control"
case "$control" in
    *'minecraft:nether_wart[age=0]'*) ;;
    *) fail "a nether wart outside the cross changed: $control" ;;
esac
if [ -n "${SHOT_DIR:-}" ]; then
    mkdir -p "$SHOT_DIR"
    ctl screenshot "$SHOT_DIR/lilac.png" >/dev/null 2>&1 || true
fi

say "lilac: a bonemealable block is bone-mealed"
# A day-old wheat is two pixels tall: an aim at its block centre passes over it
# (it read "none"), so the aim is the verified `look-at block` and it is made
# right before the click - the agent's aim is a short-lived override. The
# mana is waited out and the staff given first.
lilac_clear
end "setblock $PX $((PY - 1)) $((PZ + 1)) minecraft:farmland[moisture=7]"
end "setblock $PX $PY $((PZ + 1)) minecraft:wheat[age=0]"
# The ray from the eye to the wheat crosses the cell between them; it must be air.
end "setblock $PX $PY $((PZ + 2)) minecraft:air"
end "setblock $PX $((PY + 1)) $((PZ + 2)) minecraft:air"
ctl wait 5
goto_spot "${PX}.5" "$PY" "$((PZ + 3)).5"
ctl wait 100
give_staff 15 3 rootsclassic:lilac
wheat_before=$(block_state $PX $PY $((PZ + 1)))
wheat_uses_before=$(staff_uses_now)
ctl look-at block $PX $PY $((PZ + 1)) >/dev/null || fail "cannot aim at the wheat: $(ctl looking-at 2>&1 | head -c 240)"
echo "lilac bonemeal: looking-at $(ctl looking-at 2>&1 | head -c 240)"
ctl use-item --hold 1 >/dev/null
ctl wait 5
wheat_after=$(block_state $PX $PY $((PZ + 1)))
wheat_uses_after=$(staff_uses_now)
echo "lilac bonemeal: $wheat_before -> $wheat_after (staff uses $wheat_uses_before -> $wheat_uses_after)"
if [ "$wheat_after" = "$wheat_before" ]; then
    # Diagnostic, not the assertion: a growth powder on the same wheat tells a
    # refused `bone_meal` apart from a refused cast (the powder is spent on growth).
    ctl look-at block $PX $PY $((PZ + 1)) >/dev/null 2>&1 || true
    hold $MOD:growth_powder 1
    ctl use-item >/dev/null 2>&1 || true
    ctl wait 8
    echo "lilac bonemeal probe: a growth powder on the same wheat reads $(block_state $PX $PY $((PZ + 1)))"
fi
case "$wheat_after" in
    'minecraft:wheat[age='*']') ;;
    *) fail "the wheat is gone after the lilac cast: $wheat_after" ;;
esac
[ "$wheat_after" != "$wheat_before" ] \
    || fail "the lilac did not bone-meal the wheat: $wheat_after"

say "lilac: the whole cross is tried, not stopped at the first refusal"
# The jar's `&&` chain short-circuits after the first block that does not grow,
# though every grow has side effects; the port tries all five (a fixed defect).
# Aimed at stone, the wart beside it must still grow.
lilac_clear
end "setblock $PX $PY $((PZ + 2)) minecraft:stone"
end "setblock $((PX + 1)) $((PY - 1)) $((PZ + 2)) minecraft:soul_sand"
end "setblock $((PX + 1)) $PY $((PZ + 2)) minecraft:nether_wart[age=0]"
ctl wait 5
aim_point "${PX}.5" "${PY}.5" "$((PZ + 2)).5"
ctl wait 100
give_staff 15 3 rootsclassic:lilac
ctl use-item --hold 1 >/dev/null
ctl wait 5
beside=$(block_state $((PX + 1)) $PY $((PZ + 2)))
echo "lilac wart beside the aimed stone: $beside"
case "$beside" in
    *'age=1'*) ;;
    *) fail "aiming at stone stopped the cross: the wart beside it stayed $beside" ;;
esac
lilac_clear

if [ "$SELFTEST" = lilac ]; then
    case "$wart_after" in
        *'age=1'*) fail "SELFTEST: the lilac grew the nether wart (the check is alive) $(selftest_marker)" ;;
    esac
fi
ctl wait 25

say "sunflower: an undead target takes 5 and burns, each cow its own 3, the control untouched"
# `ComponentSunflower.doEffect`: an undead target takes 5 + 4 * potency and
# burns, with weakness and slowness; every other target takes 3 + 2 * potency.
# The jar keeps one running total across the targets and hurts the undead
# twice; this port gives each target its own share (a fixed upstream defect).
end "kill @e[type=minecraft:cow]" >/dev/null 2>&1 || true
end "kill @e[type=minecraft:zombie]" >/dev/null 2>&1 || true
# The arena runs peaceful and monsters cannot be summoned there (the life
# drain leg sets hard for its zombie the same way).
end "difficulty hard"
ctl wait 25
# NoAI freezes the mobs (no knockback, no wandering); armour 0 keeps the
# zombie's natural armour from shaving the hit.
end "summon minecraft:zombie $PX.5 $PY $((PZ + 4)).5 {NoAI:1b,Tags:[\"rootsclassic_zombie\"],attributes:[{id:\"minecraft:armor\",base:0d}]}"
end "summon minecraft:cow $((PX + 2)).5 $PY $((PZ + 4)).5 {NoAI:1b,Tags:[\"rootsclassic_cow1\"]}"
end "summon minecraft:cow $((PX - 2)).5 $PY $((PZ + 4)).5 {NoAI:1b,Tags:[\"rootsclassic_cow2\"]}"
end "summon minecraft:cow $PX.5 $PY $((PZ - 11)).5 {NoAI:1b,Tags:[\"rootsclassic_control\"]}"
ctl wait 10
ctl wait 100
entity_data() { # selector path
    ctl command "data get entity $1 $2" | jq -r '.chat[0] // ""'
}
entity_number() { # selector path
    entity_data "$1" "$2" | sed -n 's/.*data: \(-\{0,1\}[0-9][0-9.]*\)[fds]\{0,1\}$/\1/p'
}
ZOMBIE='@e[type=minecraft:zombie,tag=rootsclassic_zombie,limit=1]'
COW1='@e[type=minecraft:cow,tag=rootsclassic_cow1,limit=1]'
COW2='@e[type=minecraft:cow,tag=rootsclassic_cow2,limit=1]'
CONTROL='@e[type=minecraft:cow,tag=rootsclassic_control,limit=1]'
give_staff 15 0 rootsclassic:sunflower
aim_point "$PX.5" "$((PY + 1))" "$((PZ + 4)).5"
zombie_before=$(entity_number "$ZOMBIE" Health)
cow1_before=$(entity_number "$COW1" Health)
cow2_before=$(entity_number "$COW2" Health)
control_before=$(entity_number "$CONTROL" Health)
[ -n "$zombie_before" ] && [ -n "$cow1_before" ] && [ -n "$cow2_before" ] && [ -n "$control_before" ] \
    || fail "cannot read a target's health (zombie $zombie_before, cows $cow1_before/$cow2_before, control $control_before)"
ctl use-item --hold 1 >/dev/null
# The weakness and the slowness last 15 ticks only: read them first.
zombie_effects=$(entity_data "$ZOMBIE" active_effects)
zombie_fire_reply=$(entity_data "$ZOMBIE" Fire)
zombie_after=$(entity_number "$ZOMBIE" Health)
cow1_after=$(entity_number "$COW1" Health)
cow2_after=$(entity_number "$COW2" Health)
control_after=$(entity_number "$CONTROL" Health)
cow1_effects=$(entity_data "$COW1" active_effects)
fire=$(fire_ticks "$zombie_fire_reply")
echo "sunflower cast: zombie $zombie_before -> $zombie_after (Fire ${fire:-?}, effects $zombie_effects)"
echo "sunflower cast: cow1 $cow1_before -> $cow1_after (effects $cow1_effects), cow2 $cow2_before -> $cow2_after, control $control_before -> $control_after"
diff_is "$zombie_before" "$zombie_after" -5 \
    || fail "the sunflower took $zombie_before -> $zombie_after from the zombie, expected 5"
[ -n "$fire" ] || fail "cannot read the zombie's Fire: $zombie_fire_reply"
[ "$fire" -gt 0 ] || fail "the sunflower ignited nothing (Fire $fire)"
case "$zombie_effects" in
    *weakness*) ;;
    *) fail "the sunflower left no weakness on the zombie: $zombie_effects" ;;
esac
case "$zombie_effects" in
    *slowness*) ;;
    *) fail "the sunflower left no slowness on the zombie: $zombie_effects" ;;
esac
case "$zombie_effects" in
    *'amplifier: 2'*) ;;
    *) fail "the sunflower's effects are not at amplifier 2: $zombie_effects" ;;
esac
diff_is "$cow1_before" "$cow1_after" -3 \
    || fail "the first cow took $cow1_before -> $cow1_after, expected 3"
diff_is "$cow2_before" "$cow2_after" -3 \
    || fail "the second cow took $cow2_before -> $cow2_after, expected its own 3 (the jar's running total gives 8)"
case "$cow1_effects" in
    *'id:'*) fail "the cow took an effect: $cow1_effects" ;;
esac
diff_is "$control_before" "$control_after" 0 \
    || fail "the control cow outside the box was hit ($control_before -> $control_after)"
echo "sunflower PASS: zombie -5 with Fire and weakness+slowness, both cows -3, the control untouched"
if [ -n "${SHOT_DIR:-}" ]; then
    mkdir -p "$SHOT_DIR"
    ctl screenshot "$SHOT_DIR/sunflower.png" >/dev/null 2>&1 || true
fi
if [ "$SELFTEST" = sunflower ]; then
    diff_is "$zombie_before" "$zombie_after" -5 \
        && fail "SELFTEST: the sunflower hurt the zombie (the check is alive) $(selftest_marker)"
fi
end "kill @e[type=minecraft:cow]" >/dev/null 2>&1 || true
end "kill @e[type=minecraft:zombie]" >/dev/null 2>&1 || true
end "difficulty peaceful"
ctl wait 25

say "azure bluet: the tier differential destroys what the tier can drop"
# `ComponentAzureBluet.doEffect`: the ray names a block; `destroyBlockSafe`
# destroys it when it is not "incorrect for drops" of the tier `2 + potency`
# (iron/diamond/netherite) and its destroy speed is not -1, then each of the
# six neighbours on its own 50% draw.
goto_spot "${PX}.5" "$PY" "${PZ}.5"
ctl command "gamemode creative @s" >/dev/null
ctl command "effect clear @s" >/dev/null 2>&1 || true
AZX=$PX AZY=$((PY + 1)) AZZ=$((PZ + 3))
azure_place() { # block
    end "setblock $AZX $AZY $AZZ $1"
}
azure_aim() {
    aim_point "$AZX.5" "$AZY.5" "$AZZ.5"
    echo "azure bluet aim: $(ctl looking-at 2>&1 | head -c 240)"
}
# A clear corridor from the eye to the target.
end "fill $AZX $PY $((PZ + 1)) $AZX $((PY + 2)) $((PZ + 5)) minecraft:air"
azure_place minecraft:obsidian
ctl wait 5
ctl wait 100
give_staff 15 0 rootsclassic:azure_bluet
obsidian_before=$(block_state $AZX $AZY $AZZ)
azure_aim
ctl use-item --hold 1 >/dev/null
ctl wait 5
obsidian_after=$(block_state $AZX $AZY $AZZ)
echo "azure bluet cast (potency 0, iron tier): $obsidian_before -> $obsidian_after"
case "$obsidian_after" in
    'minecraft:obsidian'*) ;;
    *) fail "the potency-0 cast destroyed the obsidian ($obsidian_after); iron cannot drop it" ;;
esac
ctl wait 100
give_staff 15 2 rootsclassic:azure_bluet
azure_aim
ctl use-item --hold 1 >/dev/null
ctl wait 5
obsidian_after2=$(block_state $AZX $AZY $AZZ)
echo "azure bluet cast (potency 2, netherite tier): $obsidian_after -> $obsidian_after2"
[ "$obsidian_after2" = "minecraft:air" ] \
    || fail "the potency-2 cast left $obsidian_after2, expected the obsidian destroyed"
if [ "$SELFTEST" = azure_bluet ]; then
    [ "$obsidian_after2" = "minecraft:air" ] \
        && fail "SELFTEST: the azure bluet destroyed the obsidian (the check is alive) $(selftest_marker)"
fi
# Bedrock's destroy speed is -1: even netherite never breaks it.
ctl wait 100
give_staff 15 3 rootsclassic:azure_bluet
azure_place minecraft:bedrock
ctl wait 5
bedrock_before=$(block_state $AZX $AZY $AZZ)
azure_aim
ctl use-item --hold 1 >/dev/null
ctl wait 5
bedrock_after=$(block_state $AZX $AZY $AZZ)
echo "azure bluet cast (potency 3, netherite tier, bedrock): $bedrock_before -> $bedrock_after"
[ "$bedrock_after" = "minecraft:bedrock" ] \
    || fail "the potency-3 cast destroyed the bedrock ($bedrock_after); its destroy speed is -1"
if [ -n "${SHOT_DIR:-}" ]; then
    mkdir -p "$SHOT_DIR"
    ctl screenshot "$SHOT_DIR/azure-bluet.png" >/dev/null 2>&1 || true
fi
azure_place minecraft:air
ctl wait 25

say "white tulip: the spell hurts and slows a cow, the control outside the box is untouched"
# `ComponentWhiteTulip.doEffect`: every living target in the spell box but the
# caster is hurt for `(int) (5 + 3 * potency)` and gets slowness for
# `200 + 100 * potency` ticks at amplifier `potency`; a player target is
# skipped only when `disablePVP` is on.
end "kill @e[type=minecraft:cow]" >/dev/null 2>&1 || true
ctl wait 25
end "summon minecraft:cow $PX.5 $PY $((PZ + 4)).5 {NoAI:1b,Tags:[\"rootsclassic_cow1\"]}"
end "summon minecraft:cow $PX.5 $PY $((PZ - 11)).5 {NoAI:1b,Tags:[\"rootsclassic_cow2\"]}"
ctl wait 10
# The earlier casts spent mana; regeneration refills it before this cast.
ctl wait 100
tulip_read() { # tag field
    ctl command "data get entity @e[type=minecraft:cow,tag=$1,limit=1] $2" | jq -r '.chat[0] // ""'
}
# A scalar reply is a sentence: "… has the following entity data: 10.0f".
tulip_number() { echo "$1" | sed -n 's/.*data: \(-\{0,1\}[0-9][0-9.]*\)[fFdDsS]\{0,1\}$/\1/p'; }
give_staff 15 0 rootsclassic:white_tulip
aim_point "$PX.5" "$((PY + 1))" "$((PZ + 4)).5"
cow_before=$(tulip_number "$(tulip_read rootsclassic_cow1 Health)")
control_before=$(tulip_number "$(tulip_read rootsclassic_cow2 Health)")
ctl use-item --hold 1 >/dev/null
ctl wait 2
cow_after=$(tulip_number "$(tulip_read rootsclassic_cow1 Health)")
cow_effects=$(tulip_read rootsclassic_cow1 active_effects)
control_after=$(tulip_number "$(tulip_read rootsclassic_cow2 Health)")
echo "white tulip cast: cow $cow_before -> $cow_after ($cow_effects); control $control_before -> $control_after"
diff_is "$cow_before" "$cow_after" -5 \
    || fail "the white tulip cast did not take 5 health ($cow_before -> $cow_after)"
case "$cow_effects" in
    *minecraft:slowness*) ;;
    *) fail "the white tulip gave no slowness: $cow_effects" ;;
esac
# SNBT omits a zero amplifier, so at potency 0 the field must be ABSENT (any
# `amplifier:` would be a raised one), and the duration is the jar's 200 ticks
# (read a few ticks after the cast).
case "$cow_effects" in
    *'amplifier:'*) fail "the slowness carries an amplifier at potency 0: $cow_effects" ;;
esac
slow_ticks=$(echo "$cow_effects" | sed -n 's/.*duration: \([0-9]*\).*/\1/p')
[ -n "$slow_ticks" ] && [ "$slow_ticks" -ge 150 ] && [ "$slow_ticks" -le 200 ] \
    || fail "the slowness lasts ${slow_ticks:-?} ticks, not the ~200 of potency 0"
diff_is "$control_before" "$control_after" 0 \
    || fail "the control cow outside the box was hit ($control_before -> $control_after)"
echo "white tulip PASS: cow $cow_before -> $cow_after with slowness 0, the control untouched"
if [ -n "${SHOT_DIR:-}" ]; then
    mkdir -p "$SHOT_DIR"
    ctl screenshot "$SHOT_DIR/white-tulip.png" >/dev/null 2>&1 || true
fi
if [ "$SELFTEST" = white_tulip ]; then
    diff_is "$cow_before" "$cow_after" -5 \
        && fail "SELFTEST: the white tulip hurt the cow (the check is alive) $(selftest_marker)"
fi
end "kill @e[type=minecraft:cow]" >/dev/null 2>&1 || true
ctl wait 25

say "blue orchid: the aimed grass turns to dirt and a cow in the box is lifted"
# `ComponentBlueOrchid.doEffect`: the aimed block must be a soil family; a grass
# block becomes dirt at the aim and the same state is written above it; every
# living target in `pos +/- size` but the caster gets
# `Motion.y = 0.65 + nextDouble() + 0.25 * potency`; and the jar's decoration
# ring around the aimed block is written on its own draws.
BO=44; BOY=120; BOZ=36
end "fill 43 120 33 45 124 37 minecraft:air"
end "setblock $BO $BOY $BOZ minecraft:grass_block"
end "kill @e[type=minecraft:cow]" >/dev/null 2>&1 || true
ctl wait 25
end "summon minecraft:cow 46.5 120 36.5 {NoAI:1b,Tags:[\"rootsclassic_cow_in\"]}"
end "summon minecraft:cow 44.5 120 25.5 {NoAI:1b,Tags:[\"rootsclassic_cow_out\"]}"
ctl wait 10
# The earlier casts spent mana; regeneration refills it before this cast.
ctl wait 100
motion_y() { # tag -> Motion[1] (a double, printed with its d suffix)
    local reply
    reply=$(ctl command "data get entity @e[type=minecraft:cow,tag=$1,limit=1] Motion" | jq -r '.chat[0] // ""')
    echo "$reply" | sed -n 's/.*\[[^,]*,[[:space:]]*\([^,]*\),[^]]*\].*/\1/p' | tr -d 'dD'
}
give_staff 15 0 rootsclassic:blue_orchid
goto_spot 44.5 120 33.5
aim_point 44.5 120.5 36.5
aimed_before=$(block_name $BO $BOY $BOZ)
in_before=$(motion_y rootsclassic_cow_in)
out_before=$(motion_y rootsclassic_cow_out)
ctl use-item --hold 1 >/dev/null
ctl wait 3
aimed_after=$(block_name $BO $BOY $BOZ)
above_after=$(block_name $BO $((BOY + 1)) $BOZ)
twice_after=$(block_name $BO $((BOY + 2)) $BOZ)
ring_after=$(block_name $((BO - 1)) $((BOY + 1)) $BOZ)
in_after=$(motion_y rootsclassic_cow_in)
out_after=$(motion_y rootsclassic_cow_out)
echo "blue orchid cast: aimed $aimed_before -> $aimed_after, above $above_after, two above $twice_after, ring $ring_after; cow in Motion.y $in_before -> $in_after, out $out_before -> $out_after"
[ "$aimed_before" = minecraft:grass_block ] || fail "the aim is not the grass block ($aimed_before)"
[ "$aimed_after" = minecraft:dirt ] || fail "the blue orchid left the aimed block $aimed_after, expected dirt"
[ "$above_after" = minecraft:dirt ] || fail "the blue orchid left the block above $above_after, expected dirt"
[ "$twice_after" = minecraft:dirt ] || fail "the decoration's centre above is $twice_after, expected dirt"
[ "$ring_after" = minecraft:dirt ] || fail "the decoration's west neighbour is $ring_after, expected dirt"
is_gt "$in_after" 0.649 || fail "the cow in the box was not lifted (Motion.y $in_after)"
diff_is "$out_before" "$out_after" 0 || fail "the cow outside the box moved ($out_before -> $out_after)"
echo "blue orchid PASS: grass -> dirt with the ring, the cow lifted to $in_after, the control at rest"
if [ -n "${SHOT_DIR:-}" ]; then
    mkdir -p "$SHOT_DIR"
    ctl screenshot "$SHOT_DIR/blue-orchid.png" >/dev/null 2>&1 || true
fi
if [ "$SELFTEST" = blue_orchid ]; then
    [ "$aimed_after" = minecraft:dirt ] \
        && fail "SELFTEST: the blue orchid changed the aimed block (the check is alive) $(selftest_marker)"
fi
end "kill @e[type=minecraft:cow]" >/dev/null 2>&1 || true
ctl wait 25

say "pink tulip: the spell hurts two cows and heals the caster exactly once"
# `ComponentPinkTulip.doEffect`: every living target in the spell box but the
# caster is hurt for `(int) (3 + 2 * potency)`, and the caster is healed
# `targets.size() * (1 + 0.5 * potency)`. The jar performs that heal inside the
# target loop, so two targets heal twice (14 -> 18); the port applies the same
# amount once (14 -> 16) - an upstream defect fixed, like the sacrifice's and
# the sunflower's.
goto_spot "$PX.5" "$PY" "$PZ.5"
ctl command "gamemode creative @s" >/dev/null
ctl command "effect clear @s" >/dev/null 2>&1 || true
end "kill @e[type=minecraft:cow]" >/dev/null 2>&1 || true
ctl wait 25
end "summon minecraft:cow $PX.5 $PY $((PZ + 4)).5 {NoAI:1b,Tags:[\"rootsclassic_cow1\"]}"
end "summon minecraft:cow $((PX + 1)).5 $PY $((PZ + 4)).5 {NoAI:1b,Tags:[\"rootsclassic_cow2\"]}"
end "summon minecraft:cow $PX.5 $PY $((PZ - 11)).5 {NoAI:1b,Tags:[\"rootsclassic_cow3\"]}"
ctl wait 10
# The earlier casts spent mana; regeneration refills it before this cast.
ctl wait 100
give_staff 15 0 rootsclassic:pink_tulip
# The wound must land in survival (a creative player is invulnerable) and with
# no effects; the top-up first makes the 14 deterministic (20 - 6).
ctl command "gamemode survival @s" >/dev/null
ctl command "effect clear @s" >/dev/null 2>&1 || true
ctl command "effect give @s minecraft:instant_health 1 4" >/dev/null
ctl wait 4
ctl command "damage @s 6 generic" >/dev/null
ctl wait 4
ctl command "gamemode creative @s" >/dev/null
ctl wait 2
pink_player_before=$(health)
diff_is "$pink_player_before" 14.0 0 \
    || fail "the wound did not leave the player at 14 ($pink_player_before)"
pink_cow1_before=$(tulip_number "$(tulip_read rootsclassic_cow1 Health)")
pink_cow2_before=$(tulip_number "$(tulip_read rootsclassic_cow2 Health)")
pink_control_before=$(tulip_number "$(tulip_read rootsclassic_cow3 Health)")
aim_point "$PX.5" "$((PY + 1))" "$((PZ + 4)).5"
ctl use-item --hold 1 >/dev/null
ctl wait 5
pink_player_after=$(health)
pink_cow1_after=$(tulip_number "$(tulip_read rootsclassic_cow1 Health)")
pink_cow2_after=$(tulip_number "$(tulip_read rootsclassic_cow2 Health)")
pink_control_after=$(tulip_number "$(tulip_read rootsclassic_cow3 Health)")
echo "pink tulip cast: player $pink_player_before -> $pink_player_after (the fixed one heal of 2; the jar's loop would read 18.0)"
echo "pink tulip targets: cow1 $pink_cow1_before -> $pink_cow1_after, cow2 $pink_cow2_before -> $pink_cow2_after, control $pink_control_before -> $pink_control_after"
diff_is "$pink_cow1_before" "$pink_cow1_after" -3 \
    || fail "the pink tulip did not take 3 from the first cow ($pink_cow1_before -> $pink_cow1_after)"
diff_is "$pink_cow2_before" "$pink_cow2_after" -3 \
    || fail "the pink tulip did not take 3 from the second cow ($pink_cow2_before -> $pink_cow2_after)"
diff_is "$pink_player_before" "$pink_player_after" 2 \
    || fail "the pink tulip healed $pink_player_before -> $pink_player_after, expected exactly +2 (the jar's loop would be +4)"
diff_is "$pink_control_before" "$pink_control_after" 0 \
    || fail "the control cow outside the box was hurt or healed ($pink_control_before -> $pink_control_after)"
echo "pink tulip PASS: two cows -3 each, the caster +2 once, the control untouched"
if [ -n "${SHOT_DIR:-}" ]; then
    mkdir -p "$SHOT_DIR"
    ctl screenshot "$SHOT_DIR/pink-tulip.png" >/dev/null 2>&1 || true
fi
if [ "$SELFTEST" = pink_tulip ]; then
    diff_is "$pink_player_before" "$pink_player_after" 2 \
        && fail "SELFTEST: the pink tulip healed the caster (the check is alive) $(selftest_marker)"
fi
resist
end "kill @e[type=minecraft:cow]" >/dev/null 2>&1 || true
ctl wait 25

say "lily pad: the cast waters the five blocks around its aim"
# `ComponentLilyPad.doEffect`: the ray names a block, and `water[level=15]`
# is written at its above position and at the four horizontal neighbours of
# that position wherever the block there can be replaced by water. A
# level-15 water block is not a source, so the fluid tick re-levels it a few
# ticks after the write (measured: two of five `block` reads caught 15, three
# read 2): the cast and ONE `blocks` read of the cross run in the same ctl
# script, so every position is read in one server round trip.
LX=44; LY=120; LZ=20
end "fill $((LX - 1)) $LY $((LZ - 1)) $((LX + 1)) $((LY + 2)) $((LZ + 3)) minecraft:air"
end "setblock $LX $LY $LZ minecraft:stone"
goto_spot "$LX.5" "$LY" "$((LZ + 3)).5"
ctl wait 5
# The earlier casts spent mana; regeneration refills it before this cast.
ctl wait 100
give_staff 15 0 rootsclassic:lily_pad
aim_point "$LX.5" "$((LY)).5" "$LZ.5"
lp_script=$SCRATCH/lily-pad.txt
cat > "$lp_script" <<EOF
use-item --hold 1
blocks $((LX - 1)) $((LY + 1)) $((LZ - 1)) $((LX + 1)) $((LY + 1)) $((LZ + 2))
EOF
lp_replies=$(ctl script "$lp_script" 2>&1) || true
echo "lily pad replies: $lp_replies"
lp_states=$(printf '%s\n' "$lp_replies" | jq -r '.blocks[]? | "\(.[0]),\(.[1]),\(.[2]) \(.[3])"' 2>/dev/null) || true
lp_at() { # x y z -> the state there, air when the box read lists nothing
    local found
    found=$(printf '%s\n' "$lp_states" | awk -v k="$1,$2,$3" '$1 == k { print $2 }')
    echo "${found:-minecraft:air}"
}
lp_above=$(lp_at $LX $((LY + 1)) $LZ)
lp_west=$(lp_at $((LX - 1)) $((LY + 1)) $LZ)
lp_east=$(lp_at $((LX + 1)) $((LY + 1)) $LZ)
lp_north=$(lp_at $LX $((LY + 1)) $((LZ - 1)))
lp_south=$(lp_at $LX $((LY + 1)) $((LZ + 1)))
lp_control=$(lp_at $LX $((LY + 1)) $((LZ + 2)))
echo "lily pad cast: above $lp_above, west $lp_west, east $lp_east, north $lp_north, south $lp_south, control $lp_control"
for lp_read in "$lp_above" "$lp_west" "$lp_east" "$lp_north" "$lp_south"; do
    [ "$lp_read" = "minecraft:water[level=15]" ] \
        || fail "the lily pad left $lp_read, expected minecraft:water[level=15] (replies: $lp_replies)"
done
[ "$lp_control" = minecraft:air ] \
    || fail "the control outside the cross is $lp_control, expected minecraft:air"
echo "lily pad PASS: five water writes around the aim, the control air"
if [ -n "${SHOT_DIR:-}" ]; then
    mkdir -p "$SHOT_DIR"
    ctl screenshot "$SHOT_DIR/lily-pad.png" >/dev/null 2>&1 || true
fi
if [ "$SELFTEST" = lily_pad ]; then
    [ "$lp_above" = "minecraft:water[level=15]" ] \
        && fail "SELFTEST: the lily pad wrote the water (the check is alive) $(selftest_marker)"
fi
ctl wait 10
end "fill $((LX - 1)) $LY $((LZ - 1)) $((LX + 1)) $((LY + 2)) $((LZ + 3)) minecraft:air"

say "radiant daisy: the beam takes 12 from the first cow on its line and blinds it"
# `ComponentRadiantDaisy.doEffect`: a beam of `200 + 100 * size` steps of
# `look * 0.25` starts half a block ahead of the caster at 1.5 above its feet,
# hurts the first living entity it meets in a 0.5 box for
# `12 + 3 * (potency + bounce)` and blinds it `40 + 20 * (potency + bounce)`;
# an occluding block bounces it, losing 0.5 potency per bounce. A 1000-health
# NoAI cow stays readable after the hit (a 10-health one would be gone, and a
# dead entity carries no effect list).
goto_spot "$PX.5" "$PY" "$PZ.5"
ctl command "gamemode creative @s" >/dev/null
ctl command "effect clear @s" >/dev/null 2>&1 || true
end "kill @e[type=minecraft:cow]" >/dev/null 2>&1 || true
ctl wait 25
end "summon minecraft:cow $PX.5 $PY $((PZ + 4)).5 {NoAI:1b,Tags:[\"rootsclassic_beam\"],attributes:[{id:\"minecraft:max_health\",base:1000d}],Health:1000f}"
end "summon minecraft:cow $PX.5 $PY $((PZ - 11)).5 {NoAI:1b,Tags:[\"rootsclassic_beam_off\"]}"
ctl wait 10
# The earlier casts spent mana; regeneration refills it before this cast.
ctl wait 200
give_staff 15 0 rootsclassic:radiant_daisy
aim_point "$PX.5" "$((PY + 1))" "$((PZ + 4)).5"
rd_before=$(tulip_number "$(tulip_read rootsclassic_beam Health)")
rd_off_before=$(tulip_number "$(tulip_read rootsclassic_beam_off Health)")
rd_uses=$(staff_uses_now)
ctl use-item --hold 1 >/dev/null
rd_uses_after=$(staff_uses_now)
[ "$rd_uses_after" = "$((rd_uses - 1))" ] \
    || fail "the radiant daisy cast was refused or spent no use (uses $rd_uses -> $rd_uses_after): no mana?"
rd_after=$rd_before
rd_effect=""
for i in $(seq 1 10); do
    ctl wait 2 >/dev/null
    rd_after=$(tulip_number "$(tulip_read rootsclassic_beam Health)")
    rd_effect=$(tulip_read rootsclassic_beam active_effects)
    [ "$rd_after" != "$rd_before" ] && break
done
rd_off_after=$(tulip_number "$(tulip_read rootsclassic_beam_off Health)")
echo "radiant daisy cast: cow $rd_before -> $rd_after ($rd_effect); off-line $rd_off_before -> $rd_off_after"
diff_is "$rd_before" "$rd_after" -12 \
    || fail "the radiant daisy beam did not take exactly 12 ($rd_before -> $rd_after)"
case "$rd_effect" in
    *minecraft:blindness*) ;;
    *) fail "the radiant daisy left no blindness on the cow: $rd_effect" ;;
esac
diff_is "$rd_off_before" "$rd_off_after" 0 \
    || fail "the cow off the beam's line changed ($rd_off_before -> $rd_off_after)"
echo "radiant daisy PASS: the beam took 12 and blinded, the off-line cow untouched"
if [ -n "${SHOT_DIR:-}" ]; then
    mkdir -p "$SHOT_DIR"
    ctl screenshot "$SHOT_DIR/radiant-daisy.png" >/dev/null 2>&1 || true
fi
if [ "$SELFTEST" = radiant_daisy ]; then
    [ "$rd_after" != "$rd_before" ] \
        && fail "SELFTEST: the radiant daisy beam hurt the cow (the check is alive) $(selftest_marker)"
fi
end "kill @e[type=minecraft:cow]" >/dev/null 2>&1 || true
ctl wait 25

say "poisonous potato: a real bolt takes 5 from the cow beside the aim, the far cow untouched"
# `ComponentPoisonousPotato.doEffect`: the stepped ray reaches
# `4 + 2 * (int) size` blocks and a real (not visual-only) lightning bolt
# strikes the named block. The bolt hurts every entity in its 3-block box
# for 5. The near target is a 1000-health NoAI cow (as the radiant daisy leg)
# because a 10-health one is fragile: in the family run 50687989406 it was
# gone before the first read although the same bytes had read 10 -> 5 in
# 50684490145, which proves nothing either way. With 1000 health the exact -5
# is still the assertion, and a second damage source would show as a
# different delta instead of a vanished target.
goto_spot "$PX.5" "$PY" "$PZ.5"
ctl command "gamemode creative @s" >/dev/null
ctl command "effect clear @s" >/dev/null 2>&1 || true
end "kill @e[type=minecraft:cow]" >/dev/null 2>&1 || true
# Leftover mobs from the earlier ritual and spell legs (zombies with AI) could
# hurt the target and mask the bolt's exact 5.
end "kill @e[type=!player,type=!item]" >/dev/null 2>&1 || true
# Pave past the arena's z edge so a struck cow's knockback cannot drop it into
# the End's void.
end "fill -8 119 40 48 119 48 minecraft:stone" >/dev/null 2>&1 || true
ctl wait 25
end "summon minecraft:cow $PX.5 $PY $((PZ + 7)).5 {NoAI:1b,Tags:[\"rootsclassic_bolt\"],attributes:[{id:\"minecraft:max_health\",base:1000d}],Health:1000f}"
end "summon minecraft:cow $PX.5 $PY $((PZ - 12)).5 {NoAI:1b,Tags:[\"rootsclassic_bolt_far\"]}"
ctl wait 10
# The earlier casts spent mana; regeneration refills it before this cast.
ctl wait 100
give_staff 15 0 rootsclassic:poisonous_potato
# The ray from the eye crosses the floor's top face ~6 blocks out: the bolt
# lands on the floor just before the near cow, well inside its 3-block box
# and well outside the caster's own.
aim_point "$PX.5" "$PY" "$((PZ + 6)).5"
pp_before=$(tulip_number "$(tulip_read rootsclassic_bolt Health)")
pp_far_before=$(tulip_number "$(tulip_read rootsclassic_bolt_far Health)")
pp_uses=$(staff_uses_now)
ctl use-item --hold 1 >/dev/null
pp_uses_after=$(staff_uses_now)
[ "$pp_uses_after" = "$((pp_uses - 1))" ] \
    || fail "the poisonous potato cast was refused or spent no use (uses $pp_uses -> $pp_uses_after): no mana?"
# The bolt's hurt and fire land a tick or two after the cast: read bounded.
pp_after=$pp_before
for i in $(seq 1 10); do
    ctl wait 2 >/dev/null
    pp_after=$(tulip_number "$(tulip_read rootsclassic_bolt Health)")
    [ -n "$pp_after" ] && [ "$pp_after" != "$pp_before" ] && break
done
pp_fire_reply=$(tulip_read rootsclassic_bolt Fire)
pp_fire=$(fire_ticks "$pp_fire_reply")
pp_far_after=$(tulip_number "$(tulip_read rootsclassic_bolt_far Health)")
echo "poisonous potato cast: cow $pp_before -> $pp_after, Fire ${pp_fire:-?} ($pp_fire_reply); far $pp_far_before -> $pp_far_after"
if [ -z "$pp_after" ]; then
    # Diagnostic, not the assertion: what the cows read as now.
    echo "poisonous potato cows: $(ctl entities 10 minecraft:cow)"
fi
pp_delta=$(awk -v a="$pp_before" -v b="${pp_after:-$pp_before}" 'BEGIN { printf "%.1f", a - b }')
# A vanilla bolt has `flashes` (1..=3, from its own random) and
# `LightningBolt.tick` runs `thunderHit` on every flash, so one bolt takes
# 5, 10 or 15 - measured: 5 (run 50709333524), 10 (51133657541, and the
# 10-health target of 50712046095 died from exactly 2 x 5). A visual-only
# bolt would take 0.
awk -v d="$pp_delta" 'BEGIN { exit !(d >= 5 && d <= 15 && (d % 5) == 0) }' \
    || fail "the real bolt took $pp_delta from the cow beside the aim, expected 5/10/15 (one hit per flash)"
[ -n "$pp_fire" ] || fail "cannot read the struck cow's Fire: $pp_fire_reply"
# Recorded, not asserted: the pin's `Entity.thunderHit` adds ONE tick to the
# fire counter and only ignites when it lands exactly on 0
# (`horizon-client/src/game/entities/lightning.rs`), so a cow that was not
# already burning reads Fire 0 a tick later. The port summons the game's own
# bolt and carries no fire logic of its own; the exact 5 is what proves the
# bolt is not visual-only.
echo "poisonous potato fire: Fire $pp_fire after the strike (the pin's bolt adds one tick; a fresh cow does not keep burning)"
diff_is "$pp_far_before" "$pp_far_after" 0 \
    || fail "the cow far from the strike was hit ($pp_far_before -> $pp_far_after)"
echo "poisonous potato PASS: cow $pp_before -> $pp_after from the real bolt, the far cow untouched"
if [ -n "${SHOT_DIR:-}" ]; then
    mkdir -p "$SHOT_DIR"
    ctl screenshot "$SHOT_DIR/poisonous-potato.png" >/dev/null 2>&1 || true
fi
if [ "$SELFTEST" = poisonous_potato ]; then
    [ "$pp_after" != "$pp_before" ] \
        && fail "SELFTEST: the poisonous potato bolt hurt the cow (the check is alive) $(selftest_marker)"
fi
end "kill @e[type=minecraft:cow]" >/dev/null 2>&1 || true
ctl wait 25

say "imbuer: a rod and a spell powder make a staff carrying the spell"
IX=36; IY=120; IZ=30
end "setblock $IX $((IY - 1)) $IZ minecraft:stone"
ctl command "gamemode creative @s" >/dev/null
hold $MOD:imbuer 1
goto_spot "$((IX + 2)).5" "$IY" "$((IZ + 2)).5"
ctl look-at block $IX $((IY - 1)) $IZ up >/dev/null
ctl wait 3
click_block $IX $((IY - 1)) $IZ up || fail "cannot place the imbuer"
ctl wait 5
[ "$(block_name $IX $IY $IZ)" = $MOD:imbuer ] \
    || fail "the imbuer did not place: $(block_name $IX $IY $IZ)"
ctl look-at block $IX $IY $IZ up >/dev/null
ctl wait 3
hold minecraft:stick 1
click_block $IX $IY $IZ up || fail "cannot insert the rod"
ctl wait 3
block_data $IX $IY $IZ | grep -q 'minecraft:stick' \
    || fail "the rod is not in the imbuer: $(block_data $IX $IY $IZ)"
# The powder carries a spell, so it is placed by command (not `hold`, whose
# hand check cannot match a component stack) and read back from the block.
ctl command "clear @s" >/dev/null
ctl command "item replace entity @s hotbar.0 with rootsclassic:spell_powder[minecraft:custom_data={\"rootsclassic:spell\":{effect:\"rootsclassic:allium\",potency:1,efficiency:0,size:0}}]" >/dev/null
ctl select 1 >/dev/null || fail "cannot select slot 1"
ctl wait 2
case "$(data_get SelectedItem)" in
    *rootsclassic:spell_powder*) ;;
    *) fail "cannot put the spell powder in the hand: $(data_get SelectedItem)" ;;
esac
click_block $IX $IY $IZ up || fail "cannot insert the spell powder"
ctl wait 3
block_data $IX $IY $IZ | grep -q 'rootsclassic:spell_powder' \
    || fail "the powder is not in the imbuer: $(block_data $IX $IY $IZ)"
echo "imbuer filled: $(block_data $IX $IY $IZ)"
end "kill @e[type=item]" >/dev/null 2>&1 || true
# The 41-tick craft lands on the server tick and the client learns the drop a
# tick later: read the count bounded instead of one fixed wait (the same race
# the ritual legs fixed with await_items). The block read is the diagnosis
# when the staff never appears: its slots say whether the craft ran.
staff_count=$(await_items rootsclassic:staff 1)
echo "imbuer staff items: $staff_count"
[ "$staff_count" -ge 1 ] \
    || fail "the imbuer dropped no staff (block: $(block_data $IX $IY $IZ))"
staff_reply=""
# The staff exists (await_items above counted it): a one-shot `data get` can
# still answer "No entity was found" while the client syncs it (measured
# hosted run 50499960540). Read bounded.
for i in $(seq 1 10); do
    staff_reply=$(ctl command "data get entity @e[type=item,limit=1,sort=nearest] Item" | jq -r '.chat[0] // ""')
    case "$staff_reply" in *rootsclassic:staff*) break ;; esac
    ctl wait 5 >/dev/null
done
echo "imbuer output: $staff_reply"
case "$staff_reply" in
    *rootsclassic:staff*) ;;
    *) fail "the imbuer dropped no staff: $staff_reply" ;;
esac
case "$staff_reply" in
    *rootsclassic:allium*) ;;
    *) fail "the staff carries no allium spell: $staff_reply" ;;
esac
case "$staff_reply" in
    *"potency: 1"*) ;;
    *) fail "the staff lost the powder's potency: $staff_reply" ;;
esac
block_data $IX $IY $IZ | grep -q 'count:' \
    && fail "the imbuer kept its inputs: $(block_data $IX $IY $IZ)"
echo "imbuer PASS: the staff carries the powder's spell and the slots are empty"

ctl command "gamemode creative @s" >/dev/null

# ------------------------------------------------------------ the living tools (slice 26)
# Puts one damaged stack in the hand: `hold` cannot verify a component stack
# (its check greps the id out of SelectedItem), so the damage is set by command
# and read back.
hold_damaged() { # item damage
    ctl command "clear @s" >/dev/null
    reply=$(ctl command "item replace entity @s hotbar.0 with $1[minecraft:damage=$2]" 2>&1) || true
    ctl wait 2 >/dev/null
    ctl select 1 >/dev/null || fail "cannot select slot 1"
    ctl wait 2 >/dev/null
    case "$(data_get SelectedItem)" in
        *"$1"*) return 0 ;;
        *) fail "cannot put $1 at damage $2 in the hand: $reply / $(data_get SelectedItem)" ;;
    esac
}

say "living tools: a break wears exactly one point and the tool repairs itself"
ctl command "gamemode survival @s" >/dev/null
ctl command "effect clear @s" >/dev/null
resist
# One exact wear: the living pickaxe is put at damage 50, a stone block breaks
# in front of the player, and the SelectedItem readout right after must be 51.
# The tool repairs itself on a 1/80 draw every tick, so that read can race a
# repair; a bounded retry repeats the break instead of weakening the exact
# assertion.
wear_attempt=0
while :; do
    wear_attempt=$((wear_attempt + 1))
    end "setblock 30 120 26 minecraft:stone" >/dev/null
    ctl wait 3
    hold_damaged $MOD:living_pickaxe 50
    wear_before=$(held_damage)
    [ "$wear_before" = 50 ] || fail "the living pickaxe reads damage $wear_before, expected 50"
    goto_spot 30.5 120 27.5
    ctl look-at block 30 120 26 south >/dev/null 2>&1 || true
    ctl wait 3
    wear_reply=$(ctl break 30 120 26 2>&1) || wear_reply="failed: $wear_reply"
    wear_after=$(held_damage)
    echo "living break attempt $wear_attempt: $wear_reply; damage $wear_before -> $wear_after"
    [ "$wear_after" = "$((wear_before + 1))" ] && break
    # A repair landed inside the read: retry on a fresh block.
    if [ "$wear_after" -le "$wear_before" ] && [ "$wear_attempt" -lt 3 ]; then
        echo "the self-repair landed inside the wear read; retrying the break"
        continue
    fi
    fail "the living pickaxe went $wear_before -> $wear_after, expected exactly one wear"
done
echo "living held after the break: $(data_get SelectedItem)"

say "living tools: the damaged tool repairs itself over time"
repair_waited=0
repair_now=$wear_after
while [ "$repair_now" -ge "$wear_after" ] && [ "$repair_waited" -lt 1200 ]; do
    ctl wait 40 >/dev/null
    repair_waited=$((repair_waited + 40))
    repair_now=$(held_damage)
done
echo "living repair: damage $wear_after -> $repair_now after $repair_waited ticks (1/80 per tick)"
[ "$repair_now" -lt "$wear_after" ] \
    || fail "the living pickaxe did not repair itself within 1200 ticks (stays $wear_after)"

say "living tools control: an iron pickaxe at the same damage never repairs"
end "setblock 32 120 26 minecraft:stone" >/dev/null
ctl wait 3
hold_damaged minecraft:iron_pickaxe 50
iron_before=$(held_damage)
[ "$iron_before" = 50 ] || fail "the iron pickaxe reads damage $iron_before, expected 50"
goto_spot 32.5 120 27.5
ctl look-at block 32 120 26 south >/dev/null 2>&1 || true
ctl wait 3
iron_reply=$(ctl break 32 120 26 2>&1) || iron_reply="failed: $iron_reply"
iron_after=$(held_damage)
echo "plain-tool break: $iron_reply; damage $iron_before -> $iron_after"
[ "$iron_after" = "$((iron_before + 1))" ] \
    || fail "the iron pickaxe went $iron_before -> $iron_after, expected exactly one wear"
ctl wait 200 >/dev/null
iron_later=$(held_damage)
[ "$iron_later" = "$iron_after" ] \
    || fail "the iron pickaxe repaired itself ($iron_after -> $iron_later): the repair is not the living tool's"
echo "plain-tool control PASS: iron pickaxe damage $iron_before -> $iron_after, still $iron_later after 200 ticks"

if [ -n "${SHOT_DIR:-}" ]; then
    mkdir -p "$SHOT_DIR"
    ctl screenshot "$SHOT_DIR/living-tools.png" >/dev/null 2>&1 || true
fi
if [ "$SELFTEST" = living_tool ]; then
    [ "$repair_now" -lt "$wear_after" ] \
        && fail "SELFTEST: the living tool repaired itself (the check is alive) $(selftest_marker)"
fi
end "setblock 30 120 26 minecraft:air" >/dev/null 2>&1 || true
end "setblock 32 120 26 minecraft:air" >/dev/null 2>&1 || true

# ------------------------------------------------------------ launch 2
say "launch 2: chances 0 in the config, so the same breaks forage nothing"
stop
write_config 0 0 0 0 0
launch RootsClassicE2E
arena
say "launch 2: the saved mana attachment reads back"
# A scalar `/data get` answers "<player> has the following entity data: <value>".
scalar_of() { echo "$1" | sed -n 's/.*data: \(-\{0,1\}[0-9][0-9.]*\)f\{0,1\}$/\1/p'; }
saved_attachments=$(data_get '"horizon:attachments"')
echo "saved attachments: $saved_attachments"
mana_now=$(scalar_of "$(data_get '"horizon:attachments".rootsclassic.mana.mana')")
mana_max=$(scalar_of "$(data_get '"horizon:attachments".rootsclassic.mana.maxMana')")
echo "saved mana: $mana_now of $mana_max"
if echo "$saved_attachments" | grep -q 'rootsclassic'; then
    case "$mana_now" in
        ''|*[!0-9.]*) fail "the saved attachments carry no readable mana ($mana_now)" ;;
    esac
    awk -v v="$mana_now" 'BEGIN { exit !(v >= 0 && v <= 40) }' \
        || fail "the saved mana is outside 0..=40: $mana_now"
    [ "$mana_max" = "40.0" ] \
        || fail "the saved maximum mana is not the jar's 40: $mana_max"
    echo "mana persistence PASS: $mana_now of $mana_max from horizon:attachments"
else
    # Recorded honestly: the live attachment map is not part of `/data get entity`
    # and the saved player compound showed no attachment after the relaunch.
    echo "mana persistence NOT READ: no rootsclassic attachment in the saved player data"
fi
end "setblock 12 119 4 minecraft:dirt"
end "setblock 12 120 4 minecraft:short_grass"
end "fill 16 119 2 17 119 2 minecraft:farmland[moisture=7]"
end "setblock 16 120 2 minecraft:wheat[age=7]"
end "fill 21 119 2 21 119 2 minecraft:soul_sand"
end "setblock 21 120 2 minecraft:nether_wart[age=3]"
# A chorus flower needs end stone under it, or the block update pops it.
end "setblock 25 119 4 minecraft:end_stone"
end "setblock 25 120 4 minecraft:chorus_flower"
end "fill 28 120 2 28 120 2 minecraft:oak_leaves"
ctl wait 6
for spot in "12 120 4" "16 120 2" "21 120 2" "25 120 4" "28 120 2"; do
    set -- $spot
    reply=$(break_block "$1" "$2" "$3" 2>&1) || { echo "break reply: $reply"; fail "cannot break $1,$2,$3 at chance 0"; }
    echo "$reply" | jq -c '{scenario:"chances 0",block,block_before,drops}'
    no_herb "chances 0 at $1,$2,$3" "$reply"
done
echo "config control PASS: chance 0 forages nothing"

# ------------------------------------------------------------ done
stop

if [ "$NEGATIVE" = 1 ] || [ "$SELFTEST" = 1 ]; then
    echo "FAIL: SELFTEST: shears on leaves foraged no berry (the check is alive) $(selftest_marker)" >&2
    exit 1
fi

echo "PASS: the package's own content loads (no --dev-mod) and the three herbs place on dirt, refuse stone and drop themselves; short grass, a grown crop, ripe nether wart, a chorus flower and oak leaves forage the jar's old root, verdant sprig, infernal bulb, dragon's eye and one berry at chance 1, while a young crop, young wart, stone and sheared leaves forage nothing; the same breaks forage nothing at chance 0; redcurrant heals 2, the poultice 5, elderberry clears effects, nightshade poisons, the dragon's eye teleports and old root changes nothing; the jar's recipes craft with empty wrong-ingredient controls (the powders, the bark knife and the mortar included); growth powder turns dirt to grass and grows a young crop, spending itself, and refuses stone for free; mutating powder turns a blue orchid into a flare orchid in the Nether (the player burns), a poppy into a midnight bloom in The End (skipTicks 200) and an oxeye daisy into a radiant daisy at noon (blindness), consuming its ingredients and one powder, while no fire resistance, a bystander item entity and midnight each leave the flower alone; the bark knife peels a log's bark, keeps the log's axis when it strips, wears one point per peel, does nothing on stone, and breaks at its 64th wear; the mortar takes four ingredients and a root one slot each, grinds them with the pestle into one spell powder carrying the recipe's effect and empties itself, refuses a wrong recipe keeping its slots, takes a tuning dust only under a root with capacity (the powder then carries efficiency 1) and drops its highest slot on an empty-hand click; the altar takes three ingredients one slot each, starts a ritual on a sneak empty-hand click only with the matching stone pattern, drops the crafting ritual's result after 200 ticks and empties itself, keeps its items on a wrong pattern, and the grow ritual with four lit braziers bone-meals a field and consumes both the altar and the braziers, while a healer standing stone gives a nearby pig regeneration; the summoning ritual calls one chicken to the altar with its two braziers and empties itself, and wrong ingredients summon nothing; cause_rain turns the weather to rain and banish_rain turns it back, while an altar without its incense does neither; the brazier ignores a plain click while burning, goes out on a sneak click keeping its incense, keeps it on a sneak click when unlit and gives it back on a plain one; a staff carrying a spell hurts a cow for 5 and spends a use, refuses once the mana is empty (the cow keeps its health) and casts again after the mana regenerates, and the imbuer turns a rod and a spell powder into a staff carrying that spell, while a chorus staff moves the caster 8 blocks along the look (16 at potency 1) with its y kept, a lily pad staff waters the five blocks of the cross above its aim (all read water[level=15]) while a sixth position outside the cross stays air; a radiant daisy staff's beam takes exactly 12 health from the first cow on its line and leaves it blinded, while a cow off the beam's line keeps its health; a poisonous potato staff's bolt takes 5 per flash from the cow beside its aim, leaving a far cow untouched"
echo "EXIT:0"
exit 0
