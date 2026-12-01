"""Cases for ranged-tutor-dialogue: what the original does, recorded by oracle/ranged-tutor-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world plus the kit's (the containers `inventory`,
`bankItems`, `equipment` as id -> amount, `room` for successful adds, `freeSlots`, `tutorClaim`, `now`) and its
`actions`: `register` (the dialogue), `registerOption` (GameInstructorPlugin.newInstance), `openId` (Talk-to),
`option` (npc, option: the registered NPC option handler's handle, as InteractPlugin reaches it), `handle` (c, b: the
Continue packet; the plugin sees b - 1), `close`. `sweep` is the index of an action whose recorded calls each fail
once in turn, or None.
"""

CLASS = 'content.region.misthalin.lumbridge.dialogue.RangedTutorDialogue'
OPTION_CLASS = 'content.region.misthalin.lumbridge.handlers.GameInstructorPlugin'
NPC = 1861
BOW, ARROW = 9705, 9706
NOW = 1_700_000_000_000

# Nemarti's own calls out of the dialogue library, and the Claim option's registration.
NEEDED_EVENTS = ['containsItem', 'add', 'freeSlots', 'tutorClaim', 'setTutorClaim', 'now', 'dmessage', 'npcHandlerPut']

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
    # The items' stackability, as the item definitions give it (training arrows stack; the training bow does not): the kit's Container
    # stand-in reads it from the case for a size check (oracle/content-kit/stand-ins/core/game/container/Container.java).
    out.setdefault('stackable', [9706])
    out.setdefault('unstackable', [9705])
    out.setdefault('now', NOW)
    return out, sweep


START = [REGISTER, TALK]
CLAIMING = [REGISTER, REGISTER_OPTION, CLAIM]


def cases():
    # Talk-to: the options, the basics to their end, fletching back to the options, goodbye.
    yield case('talk', START, 1)
    yield case('basics', START + [H(2)] + [H(1)] * 8, 3)
    yield case('fletching', START + [H(3)] + [H(1)] * 8 + [H(4), H(1), H(1)], 10)
    yield case('goodbye', START + [H(4), H(1), H(1)], 3)
    # Claim: the option's registration, then each refusal in the original's order.
    yield case('option registered', [REGISTER_OPTION], 0)
    yield case('claim', CLAIMING + [H(1), H(1), H(1)], 2)
    yield case('claim arrows', CLAIMING + [H(1), H(1), H(1)], 3)
    yield case('claim end', CLAIMING + [H(1), H(1), H(1)], 4)
    yield case('claim on cooldown', CLAIMING + [H(1), H(1), H(1)], 2, tutorClaim=NOW + 1)
    yield case('claim cooldown text', CLAIMING + [H(1), H(1)], 3, tutorClaim=NOW + 1)
    yield case('claim at the claim time', CLAIMING + [H(1)], None, tutorClaim=NOW)
    yield case('claim after the claim time', CLAIMING + [H(1)], None, tutorClaim=NOW - 1)
    yield case('bow in inventory', CLAIMING + [H(1), H(1)], 2, inventory={str(BOW): 1})
    yield case('bow in bank', CLAIMING + [H(1)], 2, bankItems={str(BOW): 1})
    yield case('bow worn', CLAIMING + [H(1)], 2, equipment={str(BOW): 1})
    yield case('arrows in inventory', CLAIMING + [H(1)], 2, inventory={str(ARROW): 5})
    yield case('arrows in bank', CLAIMING + [H(1)], 2, bankItems={str(ARROW): 1})
    yield case('arrows worn', CLAIMING + [H(1)], 2, equipment={str(ARROW): 30})
    yield case('one free slot', CLAIMING + [H(1)], 2, freeSlots=1)
    yield case('two free slots', CLAIMING + [H(1), H(1)], None, freeSlots=2)
    # A refused add: no message and the stage stays 99; the arrows refused: stage 230 again on every Continue.
    yield case('no room for the bow', CLAIMING + [H(1), H(1)], 2, room=0)
    yield case('no room for the arrows', CLAIMING + [H(1), H(1), H(1)], 3, room=1)
    # Talk-to ignores the claim time.
    yield case('talk on cooldown', [REGISTER, {'op': 'openId', 'key': NPC, 'npc': 0}, H(1)], None, tutorClaim=NOW + 1)
    # Lifecycle: the option without registration, the dialogue not registered, Claim closed mid-way, an unknown
    # option name, opened without arguments.
    yield case('option not registered', [REGISTER, CLAIM], 1)
    yield case('claim dialogue not registered', [REGISTER_OPTION, CLAIM], 1)
    yield case('claim closed', CLAIMING + [CLOSE, H(1)], None)
    yield case('other option', [REGISTER, REGISTER_OPTION, {'op': 'option', 'npc': 0, 'option': 'talk-to'}], None)
    yield case('opened without npc', [REGISTER, {'op': 'openId', 'key': NPC}, H(1)], 1)
    yield case('button out of range', START + [H(9), H(2)], 2)
