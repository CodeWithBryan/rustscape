"""Cases of the content kit's self-test, recorded by oracle/content-kit-selftest/generate.py.

`cases()` yields (case, sweep) as a port's cases do. The world is the magic tutor's (oracle/magic-tutor-dialogue/
cases.py): `npcs`, `now`, `inventory`, `freeSlots`, `tutorClaim`, ... The action under test is `openArgs` (key, args:
JSON true/false, ints, strings and null as themselves, {"npc": i}, {"item": [id, amount]}).
"""

CLASS = 'content.region.misthalin.lumbridge.dialogue.MagicTutorDialogue'
NPC = 4707
NOW = 1_700_000_000_000
# The claim's own calls after its 256-tile ground scan (oracle/magic-tutor-dialogue/cases.py AFTER_SCAN).
AFTER_SCAN = 24

# The claim branch's calls: reached only through the two-argument open.
NEEDED_EVENTS = ['tutorClaim', 'now', 'newItem']

REGISTER = {'op': 'register', 'class': CLASS}


def H(b):
    return {'op': 'handle', 'b': b}


def OPEN(*args):
    return {'op': 'openArgs', 'key': NPC, 'args': list(args)}


def case(name, actions, sweep=None, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', [NPC])
    # The items' stackability, as the item definitions give it (air and mind runes stack): the kit's Container
    # stand-in reads it from the case for a size check (oracle/content-kit/stand-ins/core/game/container/Container.java).
    out.setdefault('stackable', [556, 558])
    out.setdefault('unstackable', [])
    out.setdefault('now', NOW)
    return out, sweep


def cases():
    # open(id, npc, true): the claim branch (args.length == 2), here with a claim still pending (the cheeky line) and
    # with none (the scan and the runes).
    yield case('npc and true, claim pending', [REGISTER, OPEN({'npc': 0}, True), H(1)], 1, tutorClaim=NOW + 1000)
    yield case('npc and true, claim', [REGISTER, OPEN({'npc': 0}, True), H(1)], 1, sweepLast=AFTER_SCAN, freeSlots=28)
    # One argument: the greeting, as Talk-to.
    yield case('npc alone', [REGISTER, OPEN({'npc': 0}), H(1)], 1)
    # Each kind where the NPC is read: null stores a null npc; an Item, a boolean, an int or a string fails the cast.
    yield case('null, int and string', [REGISTER, OPEN(None, 3, 'x'), H(1)], 1)
    yield case('item and npc', [REGISTER, OPEN({'item': [995, 7]}, {'npc': 0})], 1)
    yield case('booleans', [REGISTER, OPEN(True, True)], 1)
    yield case('int', [REGISTER, OPEN(5)], 1)
    yield case('string', [REGISTER, OPEN('x', {'npc': 0})], 1)
    # No arguments: open puts the key in args[0], an Integer the NPC cast refuses.
    yield case('no arguments', [REGISTER, OPEN()], 1)
    # An NPC index out of range fails before open; after an Item, the Item is built first.
    yield case('npc out of range', [REGISTER, OPEN({'npc': 3})], 1)
    yield case('item then npc out of range', [REGISTER, OPEN({'item': [995, 1]}, {'npc': 1})], 1)
    # Unregistered: open returns false whatever the arguments.
    yield case('not registered', [OPEN({'npc': 0}, True)], 0)
