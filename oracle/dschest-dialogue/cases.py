"""Cases for dschest-dialogue: what the original DSChestDialogue does, recorded by
oracle/dschest-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (the inventory, `room`: the successful adds) and
its actions: `register`, `openArgs` (open(3802875) without arguments, DragonSlayerPlugin's call), `handle`
(Continue).
"""

CLASS = 'content.region.misthalin.varrock.quest.dragonslayer.DSChestDialogue'
KEY = 3802875
QUEST = 'content.region.misthalin.varrock.quest.dragonslayer.DragonSlayer'

NEEDED_EVENTS = ['add', 'groundCreatePlayer']

REGISTER = {'op': 'register', 'class': CLASS}
OPEN = {'op': 'openArgs', 'key': KEY, 'args': []}


def H(b):
    return {'op': 'handle', 'b': b}


def case(name, actions, sweep=None, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', [])
    out['questClasses'] = [QUEST]   # initialised first (the overlay Player), never registered: no quest call
    return out, sweep


def cases():
    start = [REGISTER, OPEN]
    yield case('the inscription', start, 1)
    for n in range(1, 4):
        yield case(f'page {n + 1}', start + [H(1)] * n, n + 1)
    yield case('the piece shown', start + [H(1)] * 4, 5)
    yield case('the piece added', start + [H(1)] * 5, 6, room=1)
    yield case('the piece dropped', start + [H(1)] * 5, 6, room=0)
    yield case('after the end', start + [H(1)] * 6, None, room=1)
