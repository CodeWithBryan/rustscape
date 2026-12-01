"""Cases for harlan-dialogue: what the original does, recorded by oracle/harlan-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, attrs, items, male, ...: see
oracle/dialogue-dsl/Harness.java `world`) plus the kit's (`settings`, `serverName`; the containers `inventory`,
`bankItems`, `equipment` as id -> amount, `room` for successful adds, `freeSlots`; `levels` as skill -> level; the
flag `skillcape` in `bank`) and its `actions`. Actions: `register`, `openId` (key, npc), `handle` (c, b: the Continue
packet; the plugin sees b - 1, so the first option is b=2), `close`. `sweep` is the index of an action whose recorded
calls each fail once in turn, or None.
"""

CLASS = 'content.region.misthalin.lumbridge.dialogue.HarlanDialogue'
NPC = 705
SWORD, SHIELD = 9703, 9704

# Recorded call names the corpus must reach (the generator fails without them): Harlan's own calls out of the
# dialogue library.
NEEDED_EVENTS = ['containsItem', 'add', 'staticLevel', 'skillcapePurchase']

REGISTER = {'op': 'register', 'class': CLASS}
TALK = {'op': 'openId', 'key': NPC, 'npc': 0}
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
    # The items' stackability, as the item definitions give it (the training sword and shield do not stack): the kit's Container
    # stand-in reads it from the case for a size check (oracle/content-kit/stand-ins/core/game/container/Container.java).
    out.setdefault('stackable', [])
    out.setdefault('unstackable', [9703, 9704])
    return out, sweep


START = [REGISTER, TALK]
# "Can you tell me about different weapon types I can use?": the player's line, four NPC pages, the options.
WEAPONS = START + [H(2)] + [H(1)] * 5
# "I'd like a training sword and shield.": the player's line; the next Continue is stage 16, the grant.
ASK = WEAPONS + [H(2)]
GRANT = len(ASK)
# "Please tell me about skillcapes.": the player's line, two NPC pages; the next Continue is stage 22.
CAPES = START + [H(3), H(1), H(1)]
DEFENCE_99 = {'levels': {'1': 99}}


def cases():
    yield case('talk', START, 1)
    yield case('weapon types', WEAPONS + [H(1)], 3)
    yield case('weapon types to the options', WEAPONS, len(WEAPONS) - 1)
    # The grant: nothing held, the sword, then the shield, then the end, and a stale Continue after it.
    yield case('grant both', ASK + [H(1)] * 4, GRANT)
    yield case('grant shield', ASK + [H(1)] * 3, GRANT + 1)
    # hasBoth counts a container holding either item once per item: two of the same item in two containers, or
    # both in one, are "both".
    yield case('has both', ASK + [H(1)] * 3, GRANT, inventory={str(SWORD): 1}, bankItems={str(SHIELD): 1})
    yield case('two swords count as both', ASK + [H(1)] * 2, GRANT, inventory={str(SWORD): 1}, equipment={str(SWORD): 1})
    yield case('both worn', ASK + [H(1)] * 2, None, equipment={str(SWORD): 1, str(SHIELD): 1})
    # The shield alone: stage 16 again, so every Continue repeats the same line.
    yield case('has shield', ASK + [H(1)] * 4, GRANT, bankItems={str(SHIELD): 1})
    yield case('has sword', ASK + [H(1)] * 3, GRANT, inventory={str(SWORD): 1})
    # A refused add: end(), then the stage is still written.
    yield case('no room', ASK + [H(1)] * 3, GRANT, room=0)
    yield case('room for one', ASK + [H(1)] * 3, GRANT + 1, room=1)
    yield case('has sword no room', ASK + [H(1)] * 3, GRANT + 1, inventory={str(SWORD): 1}, room=0)
    yield case('bye after weapons', WEAPONS + [H(3), H(1), H(1)], len(WEAPONS))
    # Skillcapes: below 99 Defence back to the first options; at 99 the purchase options.
    yield case('skillcapes', CAPES + [H(1), H(4), H(1)], len(CAPES))
    yield case('skillcapes defence 98', CAPES + [H(1)], len(CAPES), levels={'1': 98})
    yield case('skillcape okay bought', CAPES + [H(1), H(2), H(1), H(2), H(1), H(1), H(1)], len(CAPES) + 4, bank={'skillcape': True}, **DEFENCE_99)
    yield case('skillcape okay refused', CAPES + [H(1), H(4), H(1), H(2), H(1), H(1)], len(CAPES) + 4, **DEFENCE_99)
    yield case('skillcape no thanks', CAPES + [H(1), H(3), H(1), H(3), H(1), H(1)], len(CAPES) + 4, **DEFENCE_99)
    yield case('bye', START + [H(4), H(1), H(1)], 3)
    # Lifecycle: not registered, opened without arguments (open reads args[0]), closed mid-way, a button no case
    # handles, another expression of Continue on the options.
    yield case('not registered', [TALK], 0)
    yield case('registered only', [REGISTER], 0)
    yield case('opened without npc', [REGISTER, {'op': 'openId', 'key': NPC}, H(1)], 1)
    yield case('closed then continue', START + [H(2), CLOSE, H(1)], None)
    yield case('closed at grant', ASK + [CLOSE, H(1)], None)
    yield case('button out of range', START + [H(9), H(1), H(2)], 2)
    yield case('weapons continue on options', WEAPONS + [H(1), H(5)], None)
