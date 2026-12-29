"""Cases for luthas-dialogue: what the original LuthasDialogue does, recorded by oracle/luthas-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, inventory, freeSlots, attrs, ...) plus this
overlay's GlobalData fields (luthasTask, karamjaBananas) and its `actions`: `register`, `openId` (Talk-to),
`openArgs` (a null NPC) and `handle` (Continue; an option is its button). `sweep` is the index of an action whose
recorded calls each fail once in turn, or None.
"""

CLASS = 'content.region.karamja.dialogue.LuthasDialogue'
NPC = 379

NEEDED_EVENTS = ['globalGet', 'globalSet', 'groundCreate', 'removeAttribute', 'setAttribute']

REGISTER = {'op': 'register', 'class': CLASS}
TALK = {'op': 'openId', 'key': NPC, 'npc': 0}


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
    out.setdefault('stackable', [995])
    # The quest kit's overlay Player (a case with questStages, here none) stores a "/save:" key without its prefix.
    out.setdefault('questStages', {})
    return out, sweep


def steps(name, actions, extra=1, **world):
    for i in range(2, len(actions) + 1):
        yield case(f'{name}: {i}', actions[:i], i - 1, **world)
    for k in range(1, extra + 1):
        yield case(f'{name}: past the end {k}', actions + C(k), None, **world)


def cases():
    start = [REGISTER, TALK]
    # No task: the greeting, the job (the task given) and the customs officer.
    yield from steps('no task: employment', start + C(1) + [O(1)] + C(4))
    yield from steps('no task: customs officer', start + C(1) + [O(2)] + C(5))
    yield case('no task: an unknown button', start + C(1) + [H(9)], 3)
    yield case('no task: an unknown button, Continue', start + C(1) + [H(9), H()], None)
    # The task given: the crate not full (fewer than ten), the empty branch at 10..29 (never: open checks 10 first).
    for n in (0, 5, 9):
        yield from steps(f'task, {n} bananas', start + C(4), luthasTask=True, karamjaBananas=n)
    # Ten or more: the payment.
    for n in (10, 30, 45):
        yield from steps(f'task, {n} bananas: paid', start + C(2), luthasTask=True, karamjaBananas=n)
    yield from steps('task, rum stashed: paid', start + C(2), luthasTask=True, karamjaBananas=10,
                     attrs={'stashed-rum': True})
    yield from steps('task, rum not stashed (false): paid', start + C(2), luthasTask=True, karamjaBananas=10,
                     attrs={'stashed-rum': False})
    yield case('task paid, full pack', start + C(2), 3, luthasTask=True, karamjaBananas=10, freeSlots=0)
    yield case('task paid, coins stack', start + C(2), 3, luthasTask=True, karamjaBananas=10, freeSlots=0,
               inventory={'995': 5})
    yield case('task paid, then talk again', start + C(2) + [TALK], None, luthasTask=True, karamjaBananas=10)
    yield case('null npc', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': [None]}], 1)
    yield case('null npc: Continue', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': [None]}, H()], None)
    yield case('no args', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': []}], 1)
