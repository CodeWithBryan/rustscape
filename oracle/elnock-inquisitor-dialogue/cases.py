"""Cases for elnock-inquisitor-dialogue: what the original does, recorded by oracle/elnock-inquisitor-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, attrs, items, male, ...: see
oracle/dialogue-dsl/Harness.java `world`) plus the kit's (`settings`, `serverName`, the containers `inventory`,
`bankItems`, `equipment`, `stackable`/`unstackable`, `room`) and this port's `elnockSupplies`, and its `actions`.
Actions: `register` (class), `openId` (key, npc), `handle` (c, b: the Continue packet; option N is button N + 1),
`close`, and the kit's `defineComponent` (class: its newInstance(null)) and `component` (iface, opcode, button,
slot, item: the ComponentPlugin set on the interface's definition, then its handle). `sweep` is the index of an
action whose recorded calls each fail once in turn, or None.
"""

CLASS = 'content.minigame.puropuro.ElnockInquisitorDialogue'
HANDLER = CLASS + '$ElnockExchangeInterfaceHandler'
NPC = 6070

# Recorded call names the corpus must reach (the generator fails without them).
NEEDED_EVENTS = [
    'definePlugin', 'componentPlugin', 'containsItem', 'add', 'groundCreatePlayer', 'isElnockSupplies',
    'setElnockSupplies', 'openComponent', 'itemZoom', 'contains', 'remove', 'removeAll', 'hasSpaceFor', 'close',
    'setVarp', 'getAttribute', 'setAttribute', 'removeAttribute', 'message', 'newItem',
]

REGISTER = {'op': 'register', 'class': CLASS}
TALK = {'op': 'openId', 'key': NPC, 'npc': 0}
DEFINE = {'op': 'defineComponent', 'class': HANDLER}
SCROLL = {'inventory': {'11273': 1}}
JARS = list(range(11238, 11258, 2))


def H(b, c=None):
    action = {'op': 'handle', 'b': b}
    if c is not None:
        action['c'] = c
    return action


def B(button, opcode=155, slot=-1, item=-1, iface=540):
    """A button of the exchange interface."""
    return {'op': 'component', 'iface': iface, 'opcode': opcode, 'button': button, 'slot': slot, 'item': item}


def case(name, actions, sweep=None, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', [NPC])
    # Coins stack; the scroll, the net, the repellent, the jars and the rewards do not (their item definitions).
    out.setdefault('stackable', [995])
    out.setdefault('unstackable', [11273, 10010, 11262, 11260, 11259, 11258] + JARS)
    return out, sweep


def inv(**items):
    return {str(k): v for k, v in items.items()}


def cases():
    start = [REGISTER, TALK]
    yield case('register', [REGISTER], 0)
    yield case('open', start, 1)
    # No scroll: the offer (stage 900), then yes, no, and a full inventory (the scroll dropped).
    yield case('no scroll', start + [H(1)], 2)
    yield case('no scroll in the bank', start + [H(1)], 2, bankItems={'11273': 1})
    yield case('no scroll worn', start + [H(1)], 2, equipment={'11273': 1})
    yield case('scroll offer', start + [H(1), H(1)], 3)
    yield case('scroll yes', start + [H(1), H(1), H(2)], 4)
    yield case('scroll yes full', start + [H(1), H(1), H(2)], 4, room=0)
    yield case('scroll yes end', start + [H(1), H(1), H(2), H(1)], 5)
    yield case('scroll yes after the end', start + [H(1), H(1), H(2), H(1), H(1)], 6)
    yield case('scroll no', start + [H(1), H(1), H(3)], 4)
    # With the scroll: the menu, and its three options.
    menu = start + [H(1)]
    yield case('menu', menu, 2, **SCROLL)
    lecture = menu + [H(2)]
    yield case('lecture', lecture, 3, **SCROLL)
    for n in range(1, 8):
        yield case('lecture %d' % n, lecture + [H(1)] * n, 3 + n, **SCROLL)
    yield case('lecture after the end', lecture + [H(1)] * 8, 11, **SCROLL)
    yield case('trade', menu + [H(3)], 3, **SCROLL)
    yield case('trade shop', menu + [H(3), H(1)], 4, **SCROLL)
    yield case('trade after the shop', menu + [H(3), H(1), H(1)], 5, **SCROLL)
    supplies = menu + [H(4)]
    yield case('equipment', supplies, 3, **SCROLL)
    yield case('equipment given', supplies + [H(1)], 4, **SCROLL)
    yield case('equipment given full', supplies + [H(1)], 4, room=1, **SCROLL)
    yield case('equipment given lines', supplies + [H(1), H(1), H(1)], 6, **SCROLL)
    yield case('equipment given end', supplies + [H(1)] * 4, 7, **SCROLL)
    yield case('equipment then again', supplies + [H(1)] * 4 + [TALK, H(1), H(4), H(1)], 11, **SCROLL)
    # Supplies already given: five jars for 25,000 coins.
    sold = supplies + [H(1)]
    rich = {'inventory': inv(**{'11273': 1, '995': 30000}), 'elnockSupplies': True}
    exact = {'inventory': inv(**{'11273': 1, '995': 25000}), 'elnockSupplies': True}
    poor = {'inventory': inv(**{'11273': 1, '995': 24999}), 'elnockSupplies': True}
    yield case('sell', sold, 4, elnockSupplies=True, **SCROLL)
    yield case('sell sigh', sold + [H(1)], 5, elnockSupplies=True, **SCROLL)
    yield case('sell price', sold + [H(1), H(1)], 6, **rich)
    yield case('sell bought', sold + [H(1), H(1), H(1)], 7, **rich)
    yield case('sell bought exact', sold + [H(1), H(1), H(1)], 7, **exact)
    yield case('sell bought full', sold + [H(1), H(1), H(1)], 7, room=0, **rich)
    yield case('sell end', sold + [H(1)] * 5, 9, **rich)
    yield case('sell poor', sold + [H(1), H(1), H(1)], 7, **poor)
    yield case('sell poor end', sold + [H(1)] * 4, 8, **poor)
    yield case('close mid-way', menu + [H(2), {'op': 'close'}, H(1)], 4, **SCROLL)

    # The exchange interface's handler.
    yield case('define handler', [DEFINE], 0)
    yield case('no handler', [B(23)], 0)
    yield case('other interface', [DEFINE, B(23, iface=541)], 1)
    yield case('confirm without a selection', [DEFINE, B(34)], 1)
    yield case('unknown button', [DEFINE, B(5)], 1)
    for b in (23, 26, 29, 32):
        yield case('select %d' % b, [DEFINE, B(b)], 1)
        yield case('reselect %d' % b, [DEFINE, B(23), B(b)], 2)
    # Each trade with what it needs, without it, and without room.
    needs = {
        23: {'11238': 3, '11240': 2, '11242': 1},
        26: {'11242': 3, '11244': 2, '11246': 1},
        29: {'11246': 3, '11248': 2, '11250': 1},
    }
    for b, items in needs.items():
        yield case('trade %d' % b, [DEFINE, B(b), B(34)], 2, inventory=dict(items))
        yield case('trade %d twice' % b, [DEFINE, B(b), B(34), B(34)], 3, inventory=dict(items))
        short = dict(items)
        short[list(short)[0]] -= 1
        yield case('trade %d short' % b, [DEFINE, B(b), B(34)], 2, inventory=short)
        last = dict(items)
        del last[list(last)[-1]]
        yield case('trade %d missing the last' % b, [DEFINE, B(b), B(34)], 2, inventory=last)
        yield case('trade %d no room' % b, [DEFINE, B(b), B(34)], 2, inventory=dict(items), freeSlots=0)
        yield case('trade %d dropped' % b, [DEFINE, B(b), B(34)], 2, inventory=dict(items), room=0)
    gen = dict(needs[29])
    yield case('generator held', [DEFINE, B(29), B(34)], 2, inventory=dict(gen, **{'11258': 1}))
    yield case('generator banked', [DEFINE, B(29), B(34)], 2, inventory=dict(gen), bankItems={'11258': 1})
    yield case('generator worn', [DEFINE, B(29), B(34)], 2, inventory=dict(gen), equipment={'11258': 1})
    # IMPLING_JAR: any one impling jar for three impling jars.
    for jar in (11238, 11248, 11256):
        yield case('jar for %d' % jar, [DEFINE, B(32), B(34)], 2, inventory={str(jar): 1})
    yield case('jar for two kinds', [DEFINE, B(32), B(34)], 2, inventory={'11250': 1, '11240': 2})
    yield case('jar without implings', [DEFINE, B(32), B(34)], 2, inventory={'11260': 1})
    yield case('jar no room', [DEFINE, B(32), B(34)], 2, inventory={'11240': 1}, freeSlots=2)
    yield case('jar dropped', [DEFINE, B(32), B(34)], 2, inventory={'11240': 1}, room=0)
    # The dialogue's trade then the exchange in one case (the interface's component refs follow).
    yield case('dialogue then exchange', menu + [H(3), H(1), DEFINE, B(32), B(34)], 7,
               inventory={'11273': 1, '11244': 1})
