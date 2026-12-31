"""Cases for captain-rovin-dialogue: what the original DemonSlayer.CaptainRovinDialogue does, recorded by
oracle/captain-rovin-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, inventory, bankItems, room, freeSlots) plus
the quest kit's `questClasses` (DemonSlayer) and `questStages`. Actions: `registerInner` (the inner dialogue class
built on a new DemonSlayer, then init()), `openId` (Talk-to) and `handle` (Continue; an option is its button).
`sweep` is the index of an action whose recorded calls each fail once in turn, or None.
"""

CLASS = 'content.region.misthalin.varrock.quest.demonslayer.DemonSlayer$CaptainRovinDialogue'
QUEST = 'content.region.misthalin.varrock.quest.demonslayer.DemonSlayer'
NPC = 884
INDEX = 16            # DemonSlayer's index
KEY = 2400

NEEDED_EVENTS = ['add', 'containsItem', 'freeSlots']

REGISTER = {'op': 'registerInner', 'class': CLASS}
TALK = {'op': 'openId', 'key': NPC, 'npc': 0}
START = [REGISTER, TALK]


def H(b=1):
    return {'op': 'handle', 'b': b}


def O(n):
    """Option n of an options interface: its button n + 1 (the first line is the title)."""
    return H(n + 1)


def C(n):
    return [H(1)] * n


def case(name, actions, sweep=None, stage=0, registered=True, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', [NPC])
    out.setdefault('unstackable', [KEY])
    out['questClasses'] = [QUEST] if registered else []
    out['questStages'] = {str(INDEX): stage}
    return out, sweep


def walk(name, prefix, steps, **kw):
    for n in range(len(steps) + 1):
        actions = prefix + steps[:n]
        yield case(f'{name} {n}', actions, len(actions) - 1, **kw)
    yield case(f'{name}: past the end', prefix + steps + [H()], None, **kw)


def cases():
    yield case('registration', [REGISTER], 0)
    yield case('unregistered quest', START, 1, registered=False)
    for stage in (0, 10, 20, 30, 100):
        yield from walk(f'{stage}: a guard', START, C(1) + [O(1)] + C(2), stage=stage)
        yield from walk(f'{stage}: the King', START, C(1) + [O(2)] + C(2), stage=stage)
        yield case(f'{stage}: unknown option', START + C(1) + [H(9)], 3, stage=stage)
        if stage != 20:
            yield from walk(f'{stage}: important', START, C(1) + [O(3)] + C(3), stage=stage)
    yield from walk('20: the demon', START, C(1) + [O(3)] + C(18), stage=20)
    yield from walk('20: the demon, no room', START + C(1) + [O(3)] + C(17), C(2), stage=20, freeSlots=0)
    yield case('20: the demon, the add refused', START + C(1) + [O(3)] + C(18), 21, stage=20, room=0)
    yield case('20: the demon, the add refused, Continue', START + C(1) + [O(3)] + C(19), 22, stage=20, room=0)
    for where, kw in [('inventory', {'inventory': {str(KEY): 1}}), ('bank', {'bankItems': {str(KEY): 1}})]:
        yield from walk(f'20: the key in the {where}', START + C(1) + [O(3)] + C(2), C(4), stage=20, **kw)
