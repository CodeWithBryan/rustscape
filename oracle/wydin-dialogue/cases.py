"""Cases for wydin-dialogue: what the original WydinDialogue and WydinDoorPlugin do, recorded by
oracle/wydin-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, inventory, equipment, bankItems, at, ...)
plus this overlay's GlobalData field wydinEmployee and its `actions`: `register`, `openId` (Talk-to), `openArgs`
(the door's open(557, true, true) and other argument lists), `handle` (Continue; an option is its button),
`registerOption` (WydinDoorPlugin.newInstance) and `sceneryOption` (the door's "open"). `sweep` is the index of an
action whose recorded calls each fail once in turn, or None.
"""

CLASS = 'content.region.asgarnia.portsarim.dialogue.WydinDialogue'
DOOR_CLASS = 'content.region.asgarnia.portsarim.handlers.WydinDoorPlugin'
NPC = 557
APRON = 1005

NEEDED_EVENTS = ['globalGet', 'globalSet', 'openShop', 'handleAutowalkDoor', 'sceneryHandlerPut', 'location']

REGISTER = {'op': 'register', 'class': CLASS}
TALK = {'op': 'openId', 'key': NPC, 'npc': 0}
DOOR_ARGS = {'op': 'openArgs', 'key': NPC, 'args': [True, True]}
OPTION = {'op': 'registerOption', 'class': DOOR_CLASS}
DOOR = {'op': 'sceneryOption', 'id': 2069, 'option': 'open', 'at': [3012, 3204, 0]}


def H(b=1):
    return {'op': 'handle', 'b': b}


def O(n):
    return H(n + 1)


def C(n):
    return [H(1)] * n


def case(name, actions, sweep=None, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', [NPC])
    out.setdefault('unstackable', [APRON])
    return out, sweep


def steps(name, actions, extra=1, **world):
    for i in range(2, len(actions) + 1):
        yield case(f'{name}: {i}', actions[:i], i - 1, **world)
    for k in range(1, extra + 1):
        yield case(f'{name}: past the end {k}', actions + C(k), None, **world)


def cases():
    start = [REGISTER, TALK]
    menu = start + C(1)
    # Not an employee.
    yield from steps('shopper: yes please', menu + [O(1)] + C(1))
    yield case('shopper: yes please, no shop', menu + [O(1)] + C(1), 3, shop=False)
    yield from steps('shopper: no thank you', menu + [O(2)] + C(1))
    yield from steps('shopper: recommend, try one', menu + [O(3)] + C(2) + [O(1)] + C(1))
    yield from steps('shopper: recommend, no', menu + [O(3)] + C(2) + [O(2)] + C(1))
    yield case('shopper: recommend, unknown button', menu + [O(3)] + C(2) + [H(9)], 6)
    yield from steps('shopper: job, no apron', menu + [O(4)] + C(7))
    for where in ('inventory', 'equipment', 'bankItems'):
        yield from steps(f'shopper: job, apron in {where}', menu + [O(4)] + C(3), **{where: {str(APRON): 1}})
    yield case('shopper: an unknown button', menu + [H(9)], 3)
    yield case('shopper: an unknown button, Continue', menu + [H(9), H()], None)
    # An employee.
    for n, extra in [(1, 1), (2, 1), (3, 2), (4, 1)]:
        yield from steps(f'employee: option {n}', menu + [O(n)] + C(extra + 1), wydinEmployee=True)
    yield case('employee: buy, no shop', menu + [O(4)] + C(2), 4, wydinEmployee=True, shop=False)
    yield case('employee: an unknown button', menu + [H(9)], 3, wydinEmployee=True)
    # Hired, then the employee's greeting.
    yield case('hired, then talk again', menu + [O(4)] + C(3) + [TALK], None, inventory={str(APRON): 1})
    # The door's lines: open(557, true, true).
    for employee in (False, True):
        yield from steps(f'door lines, employee {employee}', [REGISTER, DOOR_ARGS] + C(1), wydinEmployee=employee)
    yield case('door args false', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': [True, False]}], 1)
    yield case('door args false: an npc arg fails', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': [{'npc': 0}, False]}], 1)
    yield case('door args null', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': [True, None]}], 1)
    yield case('door args, an int', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': [True, 3]}], 1)
    yield case('three args', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': [{'npc': 0}, True, True]}], 1)
    yield case('null npc', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': [None]}], 1)
    yield case('null npc: Continue', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': [None]}, H()], None)
    yield case('null npc: shop', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': [None]}, H(), O(1), H()], 4)
    yield case('no args', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': []}], 1)
    # WydinDoorPlugin.
    yield case('door: registration', [OPTION], 0)
    for name, world in [('no apron, inside the range', dict(at=[3012, 3204, 0])),
                        ('no apron, x 3011', dict(at=[3011, 3204, 0])),
                        ('no apron, x 3018', dict(at=[3018, 3204, 0])),
                        ('no apron, x 3010', dict(at=[3010, 3204, 0])),
                        ('no apron, x 3019', dict(at=[3019, 3204, 0])),
                        ('apron worn', dict(at=[3012, 3204, 0], equipment={str(APRON): 1})),
                        ('apron held, not worn', dict(at=[3012, 3204, 0], inventory={str(APRON): 1})),
                        ('employee, no apron', dict(at=[3012, 3204, 0], wydinEmployee=True))]:
        yield case(f'door: {name}', [REGISTER, OPTION, DOOR], 2, **world)
    yield case('door: lines, then Continue', [REGISTER, OPTION, DOOR, H()], 3, at=[3012, 3204, 0])
    yield case('door: dialogue not registered', [OPTION, DOOR], 1, at=[3012, 3204, 0])
    yield case('door: another option', [REGISTER, OPTION, dict(DOOR, option='close')], None, at=[3012, 3204, 0])
