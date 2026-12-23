#!/usr/bin/env python3
"""Craft the Roots Classic slice-1 recipes in a real crafting table.

Called by tools/e2e.sh with the open game's control socket. The harness's
crafting grid is slots 100-108 row-major, result 200 (`ctl screen`). Cases:

  1. shaped `pestle`: five diorite in the jar's `X  / XX / XX` variant ->
     `rootsclassic:pestle` x1, and the stack reaches the inventory;
  2. its control: one diorite -> empty result;
  3. shapeless `rooty_stew`: wheat + bowl + old root -> `rooty_stew` x1;
  4. its control: wheat + bowl + stick -> empty;
  5. shapeless `fruit_salad`: 3 melon + apple + bowl + the four berries -> x1;
  6. its control: a stick instead of the elderberry -> empty;
  7. shapeless `healing_poultice`: redcurrant + paper + pestle + verdant sprig
     -> 2 poultices;
  8. its control: a stick instead of the redcurrant -> empty.
  9. shapeless `growth_powder`: wheat seeds + short grass + redstone + pestle
     -> 4 growth powders;
 10. its control: a stick instead of the seeds -> empty;
 11. shapeless `mutating_powder`: 4 growth powder + nether star + nether wart
     + pestle -> 1 mutating powder;
 12. its control: 3 growth powder instead of 4 -> empty;
 13. shaped `bark_knife`: 5 saplings + planks + stick in the jar's ` VV / VPV
     / SV ` pattern -> 1 bark knife;
 14. its control: a diamond instead of the stick -> empty;
  15. shaped `mortar`: five stone in the jar's `X X / X X / X` pattern -> 1
      mortar;
  16. its control: four stone and a stick -> empty.

Exits 1 on the first mismatch.
"""
import json
import subprocess
import sys


def main():
    sock, ctl, x, y, z = sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4], sys.argv[5]

    def run(*args):
        out = subprocess.run([ctl, "--socket", sock, *args], text=True,
                             capture_output=True)
        try:
            return json.loads(out.stdout)
        except json.JSONDecodeError:
            raise SystemExit(f"ctl {' '.join(args)}: {out.stdout}{out.stderr}")

    def wait(ticks=4):
        run("wait", str(ticks))

    def slots():
        # A menu can read as closed for a tick or two after it opens (the
        # server's menu packet and this read race); retry before giving up.
        screen = {}
        for _ in range(10):
            screen = run("screen")
            if "slots" in screen:
                return screen["slots"]
            wait(5)
        raise SystemExit(f"no menu is open: {screen}")

    def find(item):
        for slot in slots():
            if slot.get("item") == item:
                return slot["slot"]
        raise SystemExit(f"missing ingredient {item} in the inventory")

    def setup(items):
        try:
            run("close")
        except SystemExit:
            pass
        wait(5)
        # A death earlier in the scenario leaves the dead screen open, which
        # refuses every click: respawn before the first case and carry on.
        if run("screen").get("screen") == "dead":
            run("respawn")
            wait(20)
            run("command", "gamemode survival @s")
            wait(5)
        # The scenario runs this phase in survival for minutes with no natural
        # regeneration, and one hosted run died mid-craft at 11 HP (a harness
        # flake, not a mod failure: the dead screen then refused the table).
        # Clear any lingering effect and top the health up before every case.
        run("command", "effect clear @s")
        run("command", "effect give @s minecraft:instant_health 1 4")
        wait(2)
        print(f"  [setup] health={run('effects').get('health')}")
        run("setblock", x, y, z, "minecraft:air")
        run("setblock", x, y, z, "minecraft:crafting_table")
        # The table needs a floor: a player tp'd to the table's y with nothing
        # solid under it free-falls (measured: 5 ticks after the tp the state
        # read y - 2.11, and the interact then answered "no face ... visible"
        # from below). Read it, repair it, and say which it was.
        xi, yi, zi = int(x), int(y), int(z)
        under = run("block", str(xi), str(yi - 1), str(zi)).get("block") or ""
        print(f"  [setup] under the table: {under!r}")
        if under in ("", "minecraft:air", "unknown"):
            for dx in (-1, 0, 1):
                for dz in (-1, 0, 1):
                    run("setblock", str(xi + dx), str(yi - 1), str(zi + dz), "minecraft:stone")
            print("  [setup] the floor was open; placed a stone platform")
        wait(2)
        run("tp", str(float(x) - 0.5), str(y), str(float(z) + 0.5))
        run("command", f"tp @s {float(x) - 0.5} {y} {float(z) + 0.5}")
        wait(3)
        run("command", "clear @s")
        for item, count in items:
            run("give", item, str(count))
        wait(3)
        # The player has drifted a few blocks away from the table in some runs
        # (a knock or a stale position); the interact then refuses it out of
        # reach. Re-place and retry, printing what the state said.
        reply = run("interact", x, y, z)
        for attempt in range(1, 4):
            if not reply.get("error"):
                break
            state = run("state")
            print(f"  [open retry {attempt}] {(reply.get('error') or '')[:120]} "
                  f"dim={state.get('dimension')} screen={state.get('screen')} "
                  f"pos={(state.get('player') or {}).get('position')}")
            run("tp", str(float(x) - 0.5), str(y), str(float(z) + 0.5))
            run("command", f"tp @s {float(x) - 0.5} {y} {float(z) + 0.5}")
            wait(5)
            reply = run("interact", x, y, z)
        wait(5)
        screen = run("screen")
        print(f"  [open] title={screen.get('title')!r} slots={len(screen.get('slots') or [])} "
              f"craft_size={screen.get('craft_size')} station={screen.get('station')} "
              f"container={screen.get('container')} reply={json.dumps(reply)[:160]}")
        # A crafting table menu is 36 inventory + 9 grid (100-108) + result
        # (200): 46 entries, with craft_size 3.
        if screen.get("craft_size") != 3 or len(screen.get("slots") or []) < 46:
            raise SystemExit(f"the crafting table did not open: {json.dumps(screen)[:300]}")

    def result():
        stack = [s for s in slots() if s["slot"] == 200]
        if not stack or not stack[0].get("item"):
            return None
        return stack[0]

    def place(item, targets):
        slot = find(item)
        run("click-slot", str(slot))
        wait(1)
        for target in targets:
            reply = run("click-slot", str(target), "right")
            if reply.get("error"):
                print(f"  [place] slot {target}: {json.dumps(reply)[:160]}")
            wait(1)
        run("click-slot", str(slot))
        wait(2)

    failures = []

    def with_table(attempts, body):
        # A menu can close under a running case (the server's body snaps away
        # from the table and CraftingMenu.stillValid closes it; measured as
        # "no menu is open" right after a successful read). Re-run the whole
        # case on a fresh table instead of failing the slice run.
        for attempt in range(1, attempts + 1):
            try:
                body()
                return
            except SystemExit as e:
                msg = str(e)
                if attempt == attempts or (
                    "no menu" not in msg and "did not open" not in msg
                ):
                    raise
                print(f"  [retry {attempt}] {msg}")
                wait(10)

    def dump(tag):
        rows = []
        for slot in slots():
            if slot.get("item") and (slot["slot"] >= 100 or slot["slot"] < 36):
                rows.append(f'{slot["slot"]}:{slot["item"]}x{slot.get("count")}')
        print(f"  [{tag}] slots={len(slots())} {' '.join(rows[:24])}")

    def check(label, items, placements, want_item, want_count, take=False):
        def body():
            setup(items)
            dump("after setup")
            for item, targets in placements:
                place(item, targets)
            dump("after placing")
            got = result()
            print(f"{label} ->", json.dumps(got))
            if not got or got.get("item") != want_item or got.get("count") != want_count:
                failures.append(f"{label}: expected {want_count} {want_item}, got {got}")
                return
            if take:
                run("click-slot", "200")
                wait(5)
                # The inventory read races the server's sync, and the output
                # click itself can land while the menu is being reopened: read
                # bounded, re-take while the crafted stack is still on the
                # cursor, and deposit it before giving up.
                made = 0
                for _ in range(8):
                    inv = run("inventory")
                    made = inv["counts"].get(want_item, 0)
                    if made >= want_count:
                        break
                    carried = inv.get("carried") or {}
                    if carried.get("item") == want_item:
                        run("click-slot", "9")
                    else:
                        run("click-slot", "200")
                    wait(5)
                if made < want_count:
                    failures.append(
                        f"{label}: the crafted stack reached the inventory as {made}")
        with_table(3, body)

    def empty_control(label, items, placements):
        def body():
            setup(items)
            for item, targets in placements:
                place(item, targets)
            got = result()
            print(f"{label} ->", json.dumps(got))
            if got is not None:
                failures.append(f"{label}: control crafted {got['item']}")
        with_table(3, body)

    mod = "rootsclassic"
    check(
        "5 diorite (X  / XX / XX) -> pestle",
        [("minecraft:diorite", 5)],
        [("minecraft:diorite", ["100", "104", "105", "107", "108"])],
        f"{mod}:pestle",
        1,
        take=True,
    )
    empty_control(
        "1 diorite -> nothing",
        [("minecraft:diorite", 1)],
        [("minecraft:diorite", ["100"])],
    )
    check(
        "wheat + bowl + old root -> rooty_stew",
        [("minecraft:wheat", 1), ("minecraft:bowl", 1), (f"{mod}:old_root", 1)],
        [
            ("minecraft:wheat", ["100"]),
            ("minecraft:bowl", ["101"]),
            (f"{mod}:old_root", ["102"]),
        ],
        f"{mod}:rooty_stew",
        1,
        take=True,
    )
    empty_control(
        "wheat + bowl + stick -> nothing",
        [("minecraft:wheat", 1), ("minecraft:bowl", 1), ("minecraft:stick", 1)],
        [
            ("minecraft:wheat", ["100"]),
            ("minecraft:bowl", ["101"]),
            ("minecraft:stick", ["102"]),
        ],
    )
    check(
        "3 melon + apple + bowl + 4 berries -> fruit_salad",
        [
            ("minecraft:melon", 3),
            ("minecraft:apple", 1),
            ("minecraft:bowl", 1),
            (f"{mod}:elderberry", 1),
            (f"{mod}:whitecurrant", 1),
            (f"{mod}:blackcurrant", 1),
            (f"{mod}:redcurrant", 1),
        ],
        [
            ("minecraft:melon", ["100", "101", "102"]),
            ("minecraft:apple", ["103"]),
            ("minecraft:bowl", ["104"]),
            (f"{mod}:elderberry", ["105"]),
            (f"{mod}:whitecurrant", ["106"]),
            (f"{mod}:blackcurrant", ["107"]),
            (f"{mod}:redcurrant", ["108"]),
        ],
        f"{mod}:fruit_salad",
        1,
        take=True,
    )
    empty_control(
        "3 melon + apple + bowl + 3 berries + stick -> nothing",
        [
            ("minecraft:melon", 3),
            ("minecraft:apple", 1),
            ("minecraft:bowl", 1),
            (f"{mod}:elderberry", 1),
            (f"{mod}:whitecurrant", 1),
            (f"{mod}:blackcurrant", 1),
            ("minecraft:stick", 1),
        ],
        [
            ("minecraft:melon", ["100", "101", "102"]),
            ("minecraft:apple", ["103"]),
            ("minecraft:bowl", ["104"]),
            (f"{mod}:elderberry", ["105"]),
            (f"{mod}:whitecurrant", ["106"]),
            (f"{mod}:blackcurrant", ["107"]),
            ("minecraft:stick", ["108"]),
        ],
    )
    check(
        "redcurrant + paper + pestle + verdant sprig -> 2 poultices",
        [
            (f"{mod}:redcurrant", 1),
            ("minecraft:paper", 1),
            (f"{mod}:pestle", 1),
            (f"{mod}:verdant_sprig", 1),
        ],
        [
            (f"{mod}:redcurrant", ["100"]),
            ("minecraft:paper", ["101"]),
            (f"{mod}:pestle", ["102"]),
            (f"{mod}:verdant_sprig", ["103"]),
        ],
        f"{mod}:healing_poultice",
        2,
        take=True,
    )
    empty_control(
        "paper + pestle + verdant sprig + stick -> nothing",
        [
            ("minecraft:paper", 1),
            (f"{mod}:pestle", 1),
            (f"{mod}:verdant_sprig", 1),
            ("minecraft:stick", 1),
        ],
        [
            ("minecraft:paper", ["100"]),
            (f"{mod}:pestle", ["101"]),
            (f"{mod}:verdant_sprig", ["102"]),
            ("minecraft:stick", ["103"]),
        ],
    )
    # Slice 2: the powder chain. Both are shapeless, so the grid order only has
    # to hold the right multiset.
    check(
        "wheat seeds + short grass + redstone + pestle -> 4 growth powder",
        [
            ("minecraft:wheat_seeds", 1),
            ("minecraft:short_grass", 1),
            ("minecraft:redstone", 1),
            (f"{mod}:pestle", 1),
        ],
        [
            ("minecraft:wheat_seeds", ["100"]),
            ("minecraft:short_grass", ["101"]),
            ("minecraft:redstone", ["102"]),
            (f"{mod}:pestle", ["103"]),
        ],
        f"{mod}:growth_powder",
        4,
        take=True,
    )
    empty_control(
        "short grass + redstone + pestle + stick -> nothing",
        [
            ("minecraft:short_grass", 1),
            ("minecraft:redstone", 1),
            (f"{mod}:pestle", 1),
            ("minecraft:stick", 1),
        ],
        [
            ("minecraft:short_grass", ["100"]),
            ("minecraft:redstone", ["101"]),
            (f"{mod}:pestle", ["102"]),
            ("minecraft:stick", ["103"]),
        ],
    )
    check(
        "4 growth powder + nether star + nether wart + pestle -> mutating powder",
        [
            (f"{mod}:growth_powder", 4),
            ("minecraft:nether_star", 1),
            ("minecraft:nether_wart", 1),
            (f"{mod}:pestle", 1),
        ],
        [
            (f"{mod}:growth_powder", ["100", "101", "102", "103"]),
            ("minecraft:nether_star", ["104"]),
            ("minecraft:nether_wart", ["105"]),
            (f"{mod}:pestle", ["106"]),
        ],
        f"{mod}:mutating_powder",
        1,
        take=True,
    )
    empty_control(
        "3 growth powder + nether star + nether wart + pestle -> nothing",
        [
            (f"{mod}:growth_powder", 3),
            ("minecraft:nether_star", 1),
            ("minecraft:nether_wart", 1),
            (f"{mod}:pestle", 1),
        ],
        [
            (f"{mod}:growth_powder", ["100", "101", "102"]),
            ("minecraft:nether_star", ["103"]),
            ("minecraft:nether_wart", ["104"]),
            (f"{mod}:pestle", ["105"]),
        ],
    )

    # Slice 3: the bark knife, a shaped recipe with tag keys.
    check(
        "5 saplings + planks + stick -> bark knife",
        [
            ("minecraft:oak_sapling", 5),
            ("minecraft:oak_planks", 1),
            ("minecraft:stick", 1),
        ],
        [
            ("minecraft:oak_sapling", ["101", "102", "103", "105", "107"]),
            ("minecraft:oak_planks", ["104"]),
            ("minecraft:stick", ["106"]),
        ],
        f"{mod}:bark_knife",
        1,
        take=True,
    )
    empty_control(
        "5 saplings + planks + diamond -> nothing",
        [
            ("minecraft:oak_sapling", 5),
            ("minecraft:oak_planks", 1),
            ("minecraft:diamond", 1),
        ],
        [
            ("minecraft:oak_sapling", ["101", "102", "103", "105", "107"]),
            ("minecraft:oak_planks", ["104"]),
            ("minecraft:diamond", ["106"]),
        ],
    )

    # Slice 4: the mortar, five stones in the jar's X X / X X / X pattern.
    check(
        "5 stone (X X / X X / X) -> mortar",
        [("minecraft:stone", 5)],
        [("minecraft:stone", ["100", "102", "103", "105", "107"])],
        f"{mod}:mortar",
        1,
        take=True,
    )
    empty_control(
        "4 stone + stick -> nothing",
        [("minecraft:stone", 4), ("minecraft:stick", 1)],
        [
            ("minecraft:stone", ["100", "102", "103", "105"]),
            ("minecraft:stick", ["107"]),
        ],
    )

    # Slice 12: the imbuer, X X / L S L with tag keys.
    check(
        "2 sticks + 2 logs + chiseled stone bricks -> imbuer",
        [
            ("minecraft:stick", 2),
            ("minecraft:oak_log", 2),
            ("minecraft:chiseled_stone_bricks", 1),
        ],
        [
            ("minecraft:stick", ["100", "102"]),
            ("minecraft:oak_log", ["103", "105"]),
            ("minecraft:chiseled_stone_bricks", ["104"]),
        ],
        f"{mod}:imbuer",
        1,
        take=True,
    )
    empty_control(
        "2 sticks + 2 logs + stone -> nothing",
        [
            ("minecraft:stick", 2),
            ("minecraft:oak_log", 2),
            ("minecraft:stone", 1),
        ],
        [
            ("minecraft:stick", ["100", "102"]),
            ("minecraft:oak_log", ["103", "105"]),
            ("minecraft:stone", ["104"]),
        ],
    )

    run("close")
    wait(3)
    if failures:
        for failure in failures:
            print(f"FAIL: {failure}", file=sys.stderr)
        raise SystemExit(1)
    print("recipe PASS: pestle (shaped), rooty_stew and healing_poultice "
          "(shapeless), fruit_salad and the two powders craft; every "
          "wrong-ingredient control stays empty")


if __name__ == "__main__":
    main()
