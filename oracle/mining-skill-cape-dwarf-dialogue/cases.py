"""Cases for mining-skill-cape-dwarf-dialogue: what the original does, recorded by
oracle/mining-skill-cape-dwarf-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world plus the kit stand-ins' (`levels`: skill index to
static level, `mastered`, `freeSlots`, `inventory`: id to amount, `stackable`/`unstackable`, `room`) and its
`actions`. The plugin's handle receives the packet's button minus one: option N is button N + 1. The port's overlay
adds Container.add(Item...) (the cape and the hood in one call).
"""

CLASS = 'content.region.asgarnia.dwarfmine.dialogue.MiningSkillCapeDwarfDialogue'
NPC = 3295
MINING = '14'

# Recorded call names the corpus must reach (the generator fails without them).
NEEDED_EVENTS = ['staticLevel', 'masteredSkills', 'freeSlots', 'containsItem', 'remove', 'add', 'closeChatbox']

REGISTER = {'op': 'register', 'class': CLASS}
TALK = {'op': 'openId', 'key': NPC, 'npc': 0}
CLOSE = {'op': 'close'}
MASTER = {'levels': {MINING: 99}}
COINS = {'995': 99000}


def H(b, c=None):
    action = {'op': 'handle', 'b': b}
    if c is not None:
        action['c'] = c
    return action


def case(name, actions, sweep=None, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', [NPC])
    out.setdefault('stackable', [995])
    out.setdefault('unstackable', [9792, 9793, 9794])
    return out, sweep


def cases():
    start = [REGISTER, TALK]
    menu = start + [H(1)]
    yield case('greeting', start, 1)
    yield case('menu', menu, 2)
    # The guild: three pages, then the menu again.
    yield case('guild', menu + [H(2)], 3)
    yield case('guild page', menu + [H(2), H(1)], 4)
    yield case('guild menu', menu + [H(2), H(1), H(1)], 5)
    yield case('guild again', menu + [H(2), H(1), H(1), H(3)], 6)
    # The ore: four lines, then the else-line and the menu.
    ore = menu + [H(3)]
    yield case('ore', ore, 3)
    yield case('ore lines', ore + [H(1), H(1), H(1)], 4)
    yield case('ore else', ore + [H(1), H(1), H(1), H(1)], 7)
    yield case('ore menu', ore + [H(1), H(1), H(1), H(1), H(1)], 8)
    # No thanks.
    yield case('no thanks', menu + [H(5)], 3)
    yield case('no thanks end', menu + [H(5), H(1)], 4)
    yield case('menu out of range', menu + [H(9), H(2)], 3)
    # The skillcape: below 99 the menu again, at 99 the offer.
    cape = menu + [H(4), H(1)]
    yield case('cape question', menu + [H(4)], 3)
    yield case('cape below 99', cape + [H(1)], 5, levels={MINING: 98})
    yield case('cape below 99 again', cape + [H(1), H(4)], 6, levels={MINING: 98})
    yield case('cape 99 offer', cape + [H(1)], 5, **MASTER)
    yield case('cape 100 offer', cape + [H(1)], None, levels={MINING: 100})
    offer = cape + [H(1)]
    yield case('goodbye', offer + [H(3)], 6, **MASTER)
    yield case('goodbye end', offer + [H(3), H(1)], 7, **MASTER)
    yield case('offer out of range', offer + [H(7), H(1)], 6, **MASTER)
    buy = offer + [H(2), H(1), H(1)]
    yield case('buy', offer + [H(2)], 6, **MASTER)
    yield case('price', offer + [H(2), H(1)], 7, **MASTER)
    yield case('yes no', buy + [H(3)], 9, **MASTER)
    yield case('yes', buy + [H(2)], 9, **MASTER)
    yield case('bought', buy + [H(2), H(1)], 10, inventory=COINS, **MASTER)
    yield case('bought trimmed', buy + [H(2), H(1)], None, inventory=COINS, mastered=2, **MASTER)
    yield case('bought one mastered', buy + [H(2), H(1)], None, inventory=COINS, mastered=1, **MASTER)
    yield case('bought end', buy + [H(2), H(1), H(1)], 11, inventory=COINS, **MASTER)
    yield case('bought after end', buy + [H(2), H(1), H(1), H(1)], None, inventory=COINS, **MASTER)
    yield case('no coins', buy + [H(2), H(1)], 10, inventory={'995': 98999}, **MASTER)
    yield case('no coins end', buy + [H(2), H(1), H(1)], 11, inventory={'995': 98999}, **MASTER)
    yield case('one free slot', buy + [H(2), H(1)], 10, inventory=COINS, freeSlots=1, **MASTER)
    yield case('two free slots', buy + [H(2), H(1)], None, inventory=COINS, freeSlots=2, **MASTER)
    # remove() or add() refused: nothing is said and the stage stays 48.
    yield case('the add refused', buy + [H(2), H(1)], None, inventory=COINS, room=0, **MASTER)
    yield case('the hood refused', buy + [H(2), H(1)], None, inventory=COINS, room=1, **MASTER)
    yield case('the add refused again', buy + [H(2), H(1), H(1)], None, inventory=COINS, room=1, **MASTER)
    yield case('closed mid-way', menu + [H(2), CLOSE, H(1)], None)
    yield case('not registered', [TALK], 0)
    yield case('opened without npc', [REGISTER, {'op': 'openId', 'key': NPC}, H(1)], 1)
