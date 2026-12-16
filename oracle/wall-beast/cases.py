"""Designed corpus for WallBeastBehavior and WallBeastNTrigger."""
import random


def census(out):
    kinds = {}
    for case in out:
        for op, result in zip(case["ops"], case["expected"]):
            key = op["op"] + (":throws" if "throws" in result else "")
            kinds[key] = kinds.get(key, 0) + 1
    return dict(sorted(kinds.items()))


HELMETS = [4551, 13263, 13105, 14636, 14637]
HOLES = [(3161, 9547), (3164, 9556), (3162, 9574), (3198, 9554), (3198, 9572), (3215, 9560), (3216, 9588)]
TILES = [(3161, 9546), (3164, 9555), (3162, 9573), (3198, 9553), (3198, 9571), (3215, 9559), (3216, 9587)]


def player(at=(3161, 9546, 0), equipment=(), pulse=None):
    return dict(kind="player", location=list(at) if at else None, equipment=list(equipment), pulse=pulse)


def npc(at, id=2058):
    return dict(kind="npc", id=id, location=list(at) if at else None)


def holes():
    return {f"h{i}": npc((x, y, 0)) for i, (x, y) in enumerate(HOLES)}


def requests():
    cases = []

    def case(name, nodes, ops, repository=None, kints=()):
        if repository is None:
            repository = sorted(k for k, n in nodes.items() if n["kind"] == "npc")
        cases.append(dict(id=f"{len(cases):04d}-{name}",
                          state=dict(nodes=nodes, repository=repository, kints=list(kints)), ops=ops))

    # The behaviour's ids and hooks, the trigger's borders.
    case("ids-borders", {"h": npc((3161, 9547, 0))},
         [dict(op="ids"), dict(op="borders"), dict(op="create", self="h"), dict(op="death", self="h", killer="h")])
    case("death-by-player", {"h": npc((3161, 9547, 0), 7823), "p": player()},
         [dict(op="death", self="h", killer="p"), dict(op="create", self="h"), dict(op="create", self="h")])

    # isHelmetInEquipment: each helmet alone, none, another item, two at once.
    for h in HELMETS:
        case(f"helmet-{h}", {"p": player(equipment=[h])}, [dict(op="helmet", player="p")])
    case("helmet-none", {"p": player()}, [dict(op="helmet", player="p")])
    case("helmet-other", {"p": player(equipment=[1155, 4553])}, [dict(op="helmet", player="p")])
    case("helmet-two", {"p": player(equipment=[14637, 13263])}, [dict(op="helmet", player="p")])
    case("helmet-null", {}, [dict(op="helmet", player=None)])

    # findNearestNPC: empty, one, another id, the seven holes from each tile, ties within a tile.
    find = lambda at, id=2058: dict(op="find", at=list(at), id=id)
    case("find-empty", {}, [find((3161, 9546, 0))])
    case("find-one", {"h": npc((3161, 9547, 0))}, [find((0, 0, 0)), find((3161, 9546, 0), 7823)])
    case("find-other-id", {"w": npc((3161, 9547, 0), 7823), "h": npc((3300, 9547, 0))},
         [find((3161, 9546, 0)), find((3161, 9546, 0), 7823)])
    case("find-each-tile", holes(), [find((x, y, 0)) for x, y in TILES] + [find((3190, 9560, 0)), find((3190, 9560, 3))])
    case("find-one-null", {"h": npc(None)}, [find((3161, 9546, 0))])
    case("find-null-among", {"a": npc((3161, 9547, 0)), "b": npc(None)}, [find((3161, 9546, 0))])
    case("find-null-first", {"a": npc(None), "b": npc((3161, 9547, 0))}, [find((3161, 9546, 0))])
    # Within one tile the comparator answers 0: the repository order stands.
    near = {"a": npc((3162, 9547, 0)), "b": npc((3161, 9547, 0)), "c": npc((3160, 9547, 0)), "d": npc((3161, 9545, 0))}
    case("find-ties", near, [find((3161, 9546, 0))], repository=["a", "b", "c", "d"])
    case("find-ties-reordered", near, [find((3161, 9546, 0))], repository=["d", "c", "b", "a"])
    case("find-duplicate", {"a": npc((3170, 9547, 0)), "b": npc((3161, 9547, 0))}, [find((3161, 9546, 0))],
         repository=["a", "b", "a"])
    # Large repositories: TimSort's runs and merges with a non-transitive comparator.
    rng = random.Random(7823)
    for n, spread in [(20, 3), (40, 2), (70, 5), (140, 1), (300, 4)]:
        nodes = {f"n{i:03d}": npc((3161 + rng.randrange(-spread, spread + 1), 9546 + rng.randrange(-spread, spread + 1), 0),
                                  2058 if rng.random() < 0.85 else 7823) for i in range(n)}
        order = list(nodes)
        rng.shuffle(order)
        case(f"find-many-{n}", nodes, [find((3161, 9546, 0)), find((3161 + spread, 9546 - spread, 0))], repository=order)
    case("find-far", {"a": npc((2147483647, -2147483648, 0)), "b": npc((0, 0, 0)), "c": npc((-5, 7, 0))},
         [find((3161, 9546, 0)), find((-2147483648, 2147483647, 0))])

    # areaEnter: an NPC, no hole, a null location, each pulse, a hole without a location.
    enter = lambda who="p": dict(op="enter", entity=who)
    case("enter-npc", {"h": npc((3161, 9547, 0)), "o": npc((3161, 9546, 0), 1)}, [enter("o")])
    case("enter-no-hole", {"p": player()}, [enter()])
    case("enter-only-beast", {"p": player(), "w": npc((3161, 9547, 0), 7823)}, [enter()])
    case("enter-null-location", {"p": player(at=None), "h": npc((3161, 9547, 0))}, [enter()])
    for pulse in [None, "movement", "other"]:
        case(f"enter-pulse-{pulse}", {"p": player(pulse=pulse), "h": npc((3161, 9547, 0))}, [enter()])
    case("enter-hole-null", {"p": player(pulse="movement"), "h": npc(None)}, [enter()])
    case("enter-each-tile", {**holes(), **{f"p{i}": player(at=(x, y, 0)) for i, (x, y) in enumerate(TILES)}},
         [enter(f"p{i}") for i in range(len(TILES))])

    # The queued lambdas: the hole's (index 0) and the player's (index 1), every stage.
    run = lambda index, stage: dict(op="run", index=index, stage=stage)
    for worn, name in [((), "bare"), ((4551,), "spiny"), ((14637,), "charged"), ((1155,), "other")]:
        nodes = {"p": player(equipment=worn, pulse="movement"), "h": npc((3161, 9547, 0))}
        case(f"grab-{name}", nodes, [enter(), run(0, 0), run(1, 0), run(0, 1), run(1, 1), run(0, 2), run(1, 2)],
             kints=[13])
        case(f"grab-late-{name}", nodes, [enter(), run(0, 3), run(1, 3), run(0, -1), run(1, 7)])
    for hit in [13, 14, 15, 16, 17, 18]:
        case(f"hit-{hit}", {"p": player(), "h": npc((3161, 9547, 0))}, [enter(), run(1, 2)], kints=[hit])
    case("hit-twice", {"p": player(), "h": npc((3161, 9547, 0))}, [enter(), run(1, 2), run(1, 2), run(0, 2)],
         kints=[18, 13])
    # A helmet put on between stages.
    case("enter-twice", {"p": player(), "q": player(at=(3164, 9555, 0), equipment=[13105]), **holes()},
         [enter(), enter("q"), run(0, 0), run(2, 0), run(2, 1), run(3, 0), run(0, 1), run(1, 1)])
    return cases
