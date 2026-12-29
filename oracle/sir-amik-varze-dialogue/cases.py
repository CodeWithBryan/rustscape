"""Cases for sir-amik-varze-dialogue: what the original SirAmikVarzeDialogue does, recorded by
oracle/sir-amik-varze-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, inventory, bank, freeSlots) plus the quest
kit's `questClasses` (BlackKnightsFortress), `questStages` and `questPoints`. Actions: `register` (the dialogue),
`openId` (Talk-to), `openArgs` (a null NPC), `handle` (Continue; an option is its button). `sweep` is the index of an
action whose recorded calls each fail once in turn, or None.
"""

CLASS = 'content.region.asgarnia.falador.quest.blackknightsfortress.SirAmikVarzeDialogue'
QUEST = 'content.region.asgarnia.falador.quest.blackknightsfortress.BlackKnightsFortress'
NPC = 608
INDEX = 14            # BlackKnightsFortress's index
DOSSIER = 9589

REGISTER = {'op': 'register', 'class': CLASS}
TALK = {'op': 'openId', 'key': NPC, 'npc': 0}


def H(b=1):
    return {'op': 'handle', 'b': b}


def O(n):
    """Option n of an options interface: its button n + 1."""
    return H(n + 1)


def C(n):
    return [H(1)] * n


def case(name, actions, sweep=None, stage=0, registered=True, points=12, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', [NPC])
    out.setdefault('unstackable', [DOSSIER])
    out.setdefault('stackable', [995])
    out['questClasses'] = [QUEST] if registered else []
    out['questStages'] = {str(INDEX): stage}
    out['questPoints'] = points
    out.setdefault('questRandom', [0])  # Quest.finish's jingle draw (unseeded in the oracle)
    return out, sweep


def walk(name, prefix, steps, **kw):
    for n in range(len(steps) + 1):
        actions = prefix + steps[:n]
        yield case(f'{name} {n}', actions, len(actions) - 1, **kw)
    yield case(f'{name}: past the end', prefix + steps + [H()], None, **kw)


def cases():
    start = [REGISTER, TALK]
    yield from walk('stage 0: too few points', start, C(2), points=11)
    menu = start + C(1)
    yield from walk('stage 0: the menu', start, C(1))
    yield from walk('stage 0: looking around', menu, [O(2)] + C(1))
    seek = menu + [O(1)] + C(2)
    yield from walk('stage 0: seek', menu, [O(1)] + C(2))
    yield from walk('stage 0: laugh, accept', seek, [O(1)] + C(11) + [O(1)] + C(2))
    yield from walk('stage 0: laugh, refuse', seek, [O(1)] + C(11) + [O(2)] + C(2))
    yield from walk('stage 0: cower, give it a go', seek, [O(2)] + C(4) + [O(1)] + C(10) + [O(1)] + C(2))
    yield from walk('stage 0: cower, not ready', seek, [O(2)] + C(4) + [O(2)] + C(2))
    accept = seek + [O(1)] + C(11) + [O(1)] + C(2)
    yield case('stage 0: accept, full', accept, len(accept) - 1, freeSlots=0)
    for button in (0, 3, 9):
        yield case(f'stage 0: menu button {button}', menu + [H(button)], 2)
        yield case(f'stage 0: danger button {button}', seek + [H(button)], len(seek))
    yield from walk('stage 10: dossier lost', start, C(4), stage=10)
    yield case('stage 10: dossier held', start + C(3), 4, stage=10, inventory={str(DOSSIER): 1})
    yield case('stage 10: dossier banked', start + C(3), 4, stage=10, bankItems={str(DOSSIER): 1})
    yield case('stage 10: dossier held, end', start + C(4), None, stage=10, inventory={str(DOSSIER): 1})
    yield from walk('stage 20', start, C(2), stage=20)
    yield from walk('stage 30: the reward', start, C(5), stage=30)
    yield case('stage 30: the reward, full', start + C(5), 6, stage=30, freeSlots=0)
    yield case('stage 100: the opening', start, 1, stage=100)
    for stage in (5, 99, -1):
        yield from walk(f'stage {stage}', start, C(1), stage=stage)
    yield case('unregistered', start, 1, registered=False)
    yield case('unregistered: Continue', start + [H()], 2, registered=False)
    yield case('null npc', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': [None]}], 1)
