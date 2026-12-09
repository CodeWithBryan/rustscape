"""Designed corpus for the skill-side item handlers. Table rows are read from the pinned sources, not typed here."""
import pathlib
import re

ROOT = pathlib.Path(__file__).resolve().parents[2]
CONTENT = ROOT / "reference/server/Server/src/main/content"
CHISEL, HANDLE = 1755, 466
GRANITE_2KG, GRANITE_5KG, GRANITE_500G = 6981, 6983, 6979


def text(name):
    return (CONTENT / name).read_bytes().replace(b"\r", b"").decode("utf-8")


def pickaxe_heads():
    source = text("global/skill/gather/PickaxeRepairPlugin.kt")
    heads = [int(n) for n in re.search(r"UseWithHandler\(([\d,]+)\)", source).group(1).split(",")]
    if len(heads) != 6:
        raise RuntimeError("PickaxeRepairPlugin differs from the 6 heads this corpus expects")
    return heads


def state(**changes):
    base = dict(held={}, free=28, room=28)
    base.update(changes)
    return base


def held(*pairs):
    return {str(id): amount for id, amount in pairs}


def handle(plugin, used, with_, amount=None):
    op = dict(op="handle", plugin=plugin, used=used, **{"with": with_})
    if amount is not None:
        op["amount"] = amount
    return op


def census(out):
    kinds = {}
    for case in out:
        for op, result in zip(case["ops"], case["expected"]):
            key = op["op"] + (":" + op["plugin"] if "plugin" in op else "") + (":throws" if "throws" in result else "")
            kinds[key] = kinds.get(key, 0) + 1
    return dict(sorted(kinds.items()))


def pickaxe_cases():
    out = []
    # Every head (and some other items: the `else -> 0` product), with and without the handle and the head, and a full inventory.
    for head in pickaxe_heads() + [HANDLE, 1265, 0]:
        for holding in [held((HANDLE, 1), (head, 1)), held((head, 1)), held((HANDLE, 1)), {}, held((HANDLE, 2), (head, 3))]:
            for room in [28, 0]:
                out.append(dict(state=state(held=holding, room=room), ops=[handle("pickaxe", head, HANDLE), handle("pickaxe", head, HANDLE)]))
    # The event's own amount is the head removed.
    out.append(dict(state=state(held=held((HANDLE, 1), (480, 2))), ops=[handle("pickaxe", 480, HANDLE, 2), handle("pickaxe", 480, HANDLE, 2)]))
    return out


def granite_cases():
    out = []
    for used in [GRANITE_2KG, GRANITE_5KG, CHISEL, GRANITE_500G, 0]:
        for with_ in [CHISEL, GRANITE_2KG]:
            for free in [3, 4, 28]:
                for holding in [held((GRANITE_2KG, 1), (GRANITE_5KG, 1), (CHISEL, 1)), held((CHISEL, 1)), held((GRANITE_2KG, 2), (GRANITE_5KG, 2))]:
                    for room in [28, 1, 0]:
                        out.append(dict(state=state(held=holding, free=free, room=room), ops=[handle("granite", used, with_), handle("granite", used, with_)]))
    return out


def requests():
    cases = [dict(state=state(), ops=[dict(op="registrations")])]
    cases += pickaxe_cases()
    cases += granite_cases()
    for n, case in enumerate(cases):
        case["id"] = n
    return cases
