"""Cases for mathias-flaconry-dialogue: what the original does, recorded by oracle/mathias-flaconry-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, attrs, items, male, ...: see
oracle/dialogue-dsl/Harness.java `world`) plus the kit's (`settings`, `serverName`; the containers `inventory`,
`bankItems`, `equipment` as id -> amount, `worn` as equipment slot -> [id, amount] for get(slot), `room` for
successful adds; `skills` as skill -> level for getLevel) and this port's overlay (`equipRefused`: the equipment's
add(item, fire, fromInventory) answers false). Actions: `register`, `openId` (key, npc), `openArgs` (key, args:
FalconryPlugin's quick-falconry is open(5093, null, true)), `handle` (c, b: the Continue packet; the plugin sees
b - 1, so the first option is b=2), `close`. `sweep` is the index of an action whose recorded calls each fail once
in turn, or None.
"""

CLASS = 'content.region.kandarin.pisc.dialogue.MathiasFlaconryDialogue'
NPC = 5093
FALCON, GLOVE, COINS = 10024, 10023, 995
HUNTER = '21'

# Recorded call names the corpus must reach (the generator fails without them): the dialogue's own calls out of the
# dialogue library.
NEEDED_EVENTS = ['containsItem', 'contains', 'get', 'remove', 'addEquip', 'removeFire', 'update', 'skillLevel']

REGISTER = {'op': 'register', 'class': CLASS}
TALK = {'op': 'openId', 'key': NPC, 'npc': 0}
QUICK = {'op': 'openArgs', 'key': NPC, 'args': [None, True]}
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
    # The items' stackability, as the item definitions give it: the kit's Container stand-in reads it for a size check.
    out.setdefault('stackable', [COINS])
    out.setdefault('unstackable', [FALCON, GLOVE])
    # Nothing worn unless the case says so (the recording host reads get(slot) from "worn").
    out.setdefault('worn', {})
    return out, sweep


START = [REGISTER, TALK]
# "Hello there." (500), the greeting (501), the first options (502).
MENU = START + [H(1), H(1)]
# "What is this place?": the player's line (700), Matthias's (701), the second options (702).
PLACE = MENU + [H(3), H(1), H(1)]
# "Could I have a go with your bird?" at Hunter 43: the player's line (800), three pages (801, 802, 90), the
# price options (91).
SKILLED = {'skills': {HUNTER: 43}}
GO = MENU + [H(4), H(1), H(1), H(1), H(1)]
# "Ok, that seems reasonable.": the player's line; the next Continue is stage 95, the hire.
HIRE = GO + [H(2)]
AT_HIRE = len(HIRE)
QUICK_HIRE = [REGISTER, QUICK, H(1), H(2)]
RICH = {'inventory': {str(COINS): 500}}


def cases():
    yield case('talk', START, 1)
    yield case('quests', MENU + [H(2), H(1), H(1), H(1), H(1)], 4)
    yield case('place then quests', PLACE + [H(2), H(1), H(1), H(1), H(1)], len(PLACE))
    yield case('place then not my thing', PLACE + [H(4), H(1), H(1)], len(PLACE))
    yield case('place then falconry', PLACE + [H(5)] + [H(1)] * 6 + [H(3), H(1), H(1)], len(PLACE))
    yield case('place then a go too low', PLACE + [H(3), H(1), H(1), H(1)], len(PLACE) + 1, skills={HUNTER: 42})
    yield case('a go too low', MENU + [H(4), H(1), H(1), H(1)], len(MENU) + 1)
    yield case('a go level 43', GO + [H(3), H(1), H(1), H(1)], len(GO) - 3, **SKILLED)
    # The hire: 500 coins taken and the falcon worn, then the glove line, Matthias's last line and the end.
    yield case('hire', HIRE + [H(1), H(1), H(1), H(1)], AT_HIRE, **SKILLED, **RICH)
    yield case('hire 499 coins', HIRE + [H(1), H(1)], AT_HIRE, **SKILLED, inventory={str(COINS): 499})
    yield case('hire no coins', HIRE + [H(1), H(1)], AT_HIRE, **SKILLED)
    yield case('hire equip refused', HIRE + [H(1), H(1), H(1)], AT_HIRE, equipRefused=True, **SKILLED, **RICH)
    # Already a falcon (bank, worn or carried: the checks stop at the first), or something in the hands, shield or
    # weapon slots.
    yield case('hire falcon banked', HIRE + [H(1), H(1), H(1)], AT_HIRE, bankItems={str(FALCON): 1}, **SKILLED, **RICH)
    yield case('hire falcon carried', HIRE + [H(1), H(1), H(1)], AT_HIRE, **SKILLED,
               inventory={str(COINS): 500, str(FALCON): 1})
    yield case('hire gloves worn', HIRE + [H(1), H(1), H(1)], AT_HIRE, worn={'9': [1059, 1]}, equipment={'1059': 1},
               **SKILLED, **RICH)
    yield case('hire shield worn', HIRE + [H(1), H(1), H(1)], AT_HIRE, worn={'5': [1171, 1]}, equipment={'1171': 1},
               **SKILLED, **RICH)
    yield case('hire weapon worn', HIRE + [H(1), H(1), H(1)], AT_HIRE, worn={'3': [1277, 1]}, equipment={'1277': 1},
               **SKILLED, **RICH)
    yield case('not interested', GO + [H(3), H(1), H(1), H(1)], len(GO), **SKILLED)
    # Quick-falconry: open(5093, null, true), straight to the price (the npc field is null; the lines name 5093).
    yield case('quick', [REGISTER, QUICK, H(1)], 1)
    yield case('quick hire', QUICK_HIRE + [H(1), H(1), H(1), H(1)], len(QUICK_HIRE), **RICH)
    yield case('quick not interested', [REGISTER, QUICK, H(1), H(3), H(1), H(1)], 3)
    yield case('quick one argument', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': [{'npc': 0}]}, H(1)], 1)
    # The glove worn without the falcon: "Would you like a new one?" (900).
    LOST = dict(equipment={str(GLOVE): 1}, worn={'3': [GLOVE, 1]})
    yield case('lost falcon yes', START + [H(1), H(2), H(1), H(1), H(1), H(1)], 3, **LOST)
    yield case('lost falcon yes banked', START + [H(1), H(2), H(1), H(1), H(1)], 3,
               bankItems={str(FALCON): 1, str(GLOVE): 1}, inventory={str(GLOVE): 1}, **LOST)
    yield case('lost falcon yes refused', START + [H(1), H(2), H(1), H(1)], 3, equipRefused=True, **LOST)
    yield case('lost falcon no', START + [H(1), H(3), H(1)], 2, **LOST)
    yield case('lost falcon quick', [REGISTER, QUICK, H(1), H(2), H(1), H(1)], 1, **LOST)
    # The falcon worn or carried: "Hello again." (1000).
    BACK = START + [H(1), H(1), H(1), H(1)]
    WORN = dict(equipment={str(FALCON): 1}, worn={'3': [FALCON, 1]})
    yield case('back keep trying', BACK + [H(2), H(1), H(1), H(1)], len(BACK), **WORN)
    yield case('back leave it', BACK + [H(3), H(1), H(1), H(1)], len(BACK) + 1, **WORN)
    yield case('back leave it carried', BACK + [H(3), H(1), H(1), H(1)], len(BACK) + 1, inventory={str(FALCON): 1})
    yield case('back quick', [REGISTER, QUICK, H(1), H(1), H(1), H(1), H(3), H(1), H(1)], 1, **WORN)
    # Lifecycle: not registered, opened without arguments (open reads args[0]), closed mid-way, a button no case
    # handles, Continue on the options.
    yield case('not registered', [TALK], 0)
    yield case('opened without npc', [REGISTER, {'op': 'openId', 'key': NPC}, H(1)], 1)
    yield case('closed then continue', MENU + [CLOSE, H(1)], None)
    yield case('button out of range', MENU + [H(9), H(1), H(2)], 2)
    yield case('continue on the options', MENU + [H(1), H(1)], None)
