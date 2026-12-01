"""Cases for magic-tutor-dialogue: what the original does, recorded by oracle/magic-tutor-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world plus the kit's (the containers `inventory`,
`bankItems`, `equipment` as id -> amount, `room` for successful adds, `freeSlots`, `tutorClaim`, `now`, `ground` as
[id, x, y, z, uidMatches, dropper] with dropper "self", "other" or null) and its `actions`: `register`,
`registerOption` (GameInstructorPlugin.newInstance), `openId` (Talk-to), `option` (npc, option: the registered NPC
option handler's handle), `handle` (c, b: the Continue packet; the plugin sees b - 1), `close`. `sweep` is the index
of an action whose recorded calls each fail once in turn, or None; `sweepLast` limits it to the action's last calls
(the claim's scan reads 256 tiles before anything else).
"""

CLASS = 'content.region.misthalin.lumbridge.dialogue.MagicTutorDialogue'
OPTION_CLASS = 'content.region.misthalin.lumbridge.handlers.GameInstructorPlugin'
NPC = 4707
MIND, AIR = 558, 556
NOW = 1_700_000_000_000
# The dialogue-dsl Player's location.
X, Y = 3222, 3218

# Mikasi's own calls out of the dialogue library, and the Claim option's registration.
NEEDED_EVENTS = ['containsItem', 'add', 'freeSlots', 'tutorClaim', 'setTutorClaim', 'now', 'dmessage', 'groundItem',
                 'droppedBy', 'dropper', 'npcHandlerPut']

REGISTER = {'op': 'register', 'class': CLASS}
REGISTER_OPTION = {'op': 'registerOption', 'class': OPTION_CLASS}
TALK = {'op': 'openId', 'key': NPC, 'npc': 0}
CLAIM = {'op': 'option', 'npc': 0, 'option': 'claim'}
CLOSE = {'op': 'close'}


def H(b, c=None):
    action = {'op': 'handle', 'b': b}
    if c is not None:
        action['c'] = c
    return action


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


START = [REGISTER, TALK]
CLAIMING = [REGISTER, REGISTER_OPTION, CLAIM]
# After the scan, the claim's own calls: free slots, the four rune checks, two adds with their messages and claim
# times. 24 covers them whichever branch ends the claim.
AFTER_SCAN = 24


def cases():
    # Talk-to: the options, the basics back to the options, runes back to the options, goodbye.
    yield case('talk', START, 1)
    yield case('basics', START + [H(2)] + [H(1)] * 7 + [H(4), H(1), H(1)], 3)
    yield case('making runes', START + [H(3), H(1), H(1)], 3)
    yield case('runes back to options', START + [H(3), H(1), H(1), H(4), H(1)], 4)
    yield case('goodbye', START + [H(4), H(1), H(1)], 3)
    # Claim: the cooldown, then the scan of the 16x16 tiles north-east of the player (x outer, y inner).
    yield case('option registered', [REGISTER_OPTION], 0)
    yield case('claim on cooldown', CLAIMING + [H(1), H(1), H(1)], 2, tutorClaim=NOW + 1)
    yield case('claim cooldown text', CLAIMING + [H(1), H(1)], 3, tutorClaim=NOW + 1)
    yield case('claim', CLAIMING + [H(1), H(1)], 2, sweepLast=AFTER_SCAN)
    yield case('claim then continue', CLAIMING + [H(1), H(1)], 3)
    yield case('claim at the claim time', CLAIMING + [H(1)], None, tutorClaim=NOW)
    # The scan: a mind rune the player dropped (droppedBy), an air rune whose dropper is the player (getDropper), at
    # the first tile and further out; runes of others; runes outside the scanned square.
    yield case('dropped mind runes here', CLAIMING + [H(1), H(1)], 2, ground=[[MIND, X, Y, 0, True, None]])
    yield case('dropped air runes here', CLAIMING + [H(1), H(1)], 2, ground=[[AIR, X, Y, 0, False, 'self']])
    yield case('dropped air runes far', CLAIMING + [H(1)], 2, sweepLast=10, ground=[[AIR, X + 15, Y + 15, 0, False, 'self']])
    yield case('mind and air on one tile', CLAIMING + [H(1)], 2, ground=[[MIND, X, Y + 1, 0, True, None], [AIR, X, Y + 1, 0, False, 'self']])
    yield case('air runes of another player', CLAIMING + [H(1)], 2, sweepLast=AFTER_SCAN, ground=[[AIR, X + 2, Y, 0, False, 'other']])
    yield case('air runes without dropper', CLAIMING + [H(1)], None, ground=[[AIR, X + 2, Y, 0, False, None]])
    yield case('mind runes of another player', CLAIMING + [H(1)], 2, sweepLast=AFTER_SCAN, ground=[[MIND, X + 1, Y + 3, 0, False, 'other']])
    yield case('runes outside the scan', CLAIMING + [H(1)], None, ground=[[MIND, X - 1, Y, 0, True, None], [AIR, X, Y + 16, 0, False, 'self']])
    # After the scan: free slots, the mind or air runes held, then the adds.
    yield case('one free slot', CLAIMING + [H(1)], 2, sweepLast=AFTER_SCAN, freeSlots=1)
    yield case('mind runes held', CLAIMING + [H(1), H(1)], 3, inventory={str(MIND): 1})
    yield case('mind runes banked', CLAIMING + [H(1)], 2, sweepLast=AFTER_SCAN, bankItems={str(MIND): 3})
    yield case('air runes held', CLAIMING + [H(1), H(1)], 3, inventory={str(AIR): 1})
    yield case('air runes banked', CLAIMING + [H(1)], 2, sweepLast=AFTER_SCAN, bankItems={str(AIR): 1})
    yield case('both held', CLAIMING + [H(1), H(1)], 3, inventory={str(MIND): 1}, bankItems={str(AIR): 1})
    yield case('worn runes do not count', CLAIMING + [H(1)], None, equipment={str(MIND): 1, str(AIR): 1})
    yield case('mind held no room', CLAIMING + [H(1), H(1)], 3, inventory={str(MIND): 1}, room=0)
    yield case('air held no room', CLAIMING + [H(1), H(1)], 3, inventory={str(AIR): 1}, room=0)
    yield case('no room', CLAIMING + [H(1), H(1)], 2, sweepLast=AFTER_SCAN, room=0)
    yield case('room for one', CLAIMING + [H(1), H(1)], 2, sweepLast=AFTER_SCAN, room=1)
    # Lifecycle.
    yield case('talk on cooldown', [REGISTER, TALK, H(1)], None, tutorClaim=NOW + 1)
    yield case('option not registered', [REGISTER, CLAIM], 1)
    yield case('claim dialogue not registered', [REGISTER_OPTION, CLAIM], 1)
    yield case('claim closed', CLAIMING + [CLOSE, H(1)], None, inventory={str(MIND): 1})
    yield case('opened without npc', [REGISTER, {'op': 'openId', 'key': NPC}, H(1)], 1)
    yield case('button out of range', START + [H(9), H(2)], 2)
