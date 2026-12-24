"""Designed Lost City corpus (LostCityListeners and TreeSpiritNPC): each case a declared state and a list of operations.

The state's "player" is the acting player (location, equipment ids, Lost City "stage", "complete", "teleblocked",
"crafting" (static level), "remove" (removeItem's answer), "active"); "inCombat" answers the spirit's inCombat().
"""

DOOR = [3202, 3169, 0]           # the shed door's tile in the swamp
OUTSIDE, INSIDE = [3201, 3169, 0], [3202, 3169, 0]
STAFF = 772
SPAWN = [2862, 9734, 0]
DEFINE = {"op": "define"}


def state(location=OUTSIDE, equipment=(STAFF,), stage=21, complete=False, teleblocked=False, crafting=31,
          remove=None, active=True, in_combat=False):
    p = dict(location=list(location), equipment=list(equipment), stage=stage, complete=complete,
             teleblocked=teleblocked, crafting=crafting, active=active)
    if remove is not None:
        p["remove"] = remove
    return dict(player=p, inCombat=in_combat)


def door(at=DOOR):
    return {"op": "door", "at": list(at)}


PULSE = {"op": "pulse"}
USE = {"op": "use"}
TASK = {"op": "task"}


def census(out):
    kinds = {}
    for case in out:
        for op, result in zip(case["ops"], case["expected"]):
            key = op["op"] + (":throws" if "throws" in result else "")
            kinds[key] = kinds.get(key, 0) + 1
    return dict(sorted(kinds.items()))


def requests():
    cases = []

    def add(name, st, ops):
        cases.append(dict(name=name, state=st, ops=ops))

    add("define", state(), [DEFINE])
    add("before define", state(), [door(), USE, PULSE, TASK])
    # The shed door: walked through, then the teleport test (outside, the staff worn, past stage 20).
    for stage in (0, 10, 20, 21, 22, 99, 100):
        add(f"door at stage {stage}", state(stage=stage), [DEFINE, door()])
    add("door without the staff", state(equipment=()), [DEFINE, door()])
    add("door with other equipment", state(equipment=(1351, 1215)), [DEFINE, door()])
    add("door from inside", state(location=INSIDE), [DEFINE, door()])
    add("door from the east", state(location=[3203, 3169, 0]), [DEFINE, door()])
    add("door from another plane", state(location=[3201, 3169, 1]), [DEFINE, door()])
    add("door, no staff, inside", state(location=INSIDE, equipment=()), [DEFINE, door()])
    # The pulse: the teleport (or the teleblock), then the completion check, then the finish.
    full = [DEFINE, door(), PULSE, PULSE, PULSE, PULSE]
    add("the teleport, quest not complete", state(), full)
    add("the teleport, quest complete", state(complete=True), full)
    add("the teleport, teleblocked", state(teleblocked=True), full)
    add("the teleport, teleblocked and complete", state(teleblocked=True, complete=True), full)
    add("the teleport at stage 100", state(stage=100, complete=True), full)
    add("the door twice", state(), [DEFINE, door(), PULSE, door(), PULSE, PULSE, PULSE])
    add("pulse past the end", state(), full + [PULSE, PULSE])
    # The knife on the branch.
    for level in (1, 30, 31, 32, 99):
        add(f"knife at Crafting {level}", state(crafting=level), [DEFINE, USE, TASK])
    add("knife, the branch gone", state(remove=False), [DEFINE, USE, TASK])
    add("knife twice", state(), [DEFINE, USE, USE, TASK, TASK])
    add("knife, the task twice", state(), [DEFINE, USE, TASK, TASK])
    # TreeSpiritNPC: the constructor's flags, construct and the ids.
    add("spirit", state(), [{"op": "spirit", "at": SPAWN}, {"op": "ids", "npc": 0}])
    add("construct", state(), [{"op": "spirit", "at": SPAWN}, {"op": "construct", "npc": 0, "id": 655, "at": [1, 2, 3]},
                               {"op": "ids", "npc": 1}])
    # The tick: no target; a target near, in and out of combat; far; inactive; on another plane.
    spirit = {"op": "spirit", "at": SPAWN}
    target = {"op": "target", "npc": 0, "player": True}
    tick = {"op": "tick", "npc": 0}
    add("tick without a target", state(), [spirit, tick])
    add("tick, target cleared", state(), [spirit, target, {"op": "target", "npc": 0, "player": False}, tick])
    near = [2860, 9734, 0]
    add("tick, target near", state(location=near), [spirit, target, tick])
    add("tick, target near, in combat", state(location=near, in_combat=True), [spirit, target, tick])
    for at in ([2862, 9749, 0], [2862, 9750, 0], [2873, 9745, 0], [2872, 9745, 0], [2862, 9734, 1], [2877, 9734, 0]):
        add(f"tick, target at {at}", state(location=at), [spirit, target, tick])
    add("tick, target inactive", state(location=near, active=False), [spirit, target, tick])
    add("tick, target moves away", state(location=near), [spirit, target, tick, {"op": "move", "at": [2900, 9734, 0]}, tick])
    add("tick, target logs out", state(location=near), [spirit, target, tick, {"op": "active", "active": False}, tick])
    # The death: by the player at each stage band, by an NPC.
    for stage in (0, 10, 19, 20, 21, 100):
        add(f"death at stage {stage}", state(stage=stage), [spirit, target, {"op": "death", "npc": 0}])
    add("death by an npc", state(stage=20), [spirit, {"op": "spirit", "at": SPAWN}, {"op": "death", "npc": 0, "by": 1}])
    add("death without a target", state(stage=20), [spirit, {"op": "death", "npc": 0}])
    return cases
