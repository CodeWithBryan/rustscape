"""Cases for ernest-the-chicken: what the original ErnestDialogue does, recorded by
oracle/ernest-the-chicken/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, freeSlots) plus the quest kit's
`questClasses` (ErnestTheChicken) and `questStages`. Actions: `register` (the dialogue), `openId` (Talk-to),
`openArgs` (a null NPC), `handle` (Continue). `sweep` is the index of an action whose recorded calls each fail once
in turn, or None.
"""

CLASS = 'content.region.misthalin.draynor.quest.ernest.ErnestDialogue'
QUEST = 'content.region.misthalin.draynor.quest.ernest.ErnestTheChicken'
NPC = 287
INDEX = 19

NEEDED_EVENTS = ['npcClear', 'setVarbit']

REGISTER = {'op': 'register', 'class': CLASS}
TALK = {'op': 'openId', 'key': NPC, 'npc': 0}


def H(b=1):
    return {'op': 'handle', 'b': b}


def C(n):
    return [H(1)] * n


def case(name, actions, sweep=None, stage=0, registered=True, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', [NPC])
    out.setdefault('questRandom', [0])
    out.setdefault('stackable', [995])
    out['questClasses'] = [QUEST] if registered else []
    out['questStages'] = {str(INDEX): stage}
    return out, sweep


def walk(name, prefix, steps, **kw):
    for n in range(len(steps) + 1):
        actions = prefix + steps[:n]
        yield case(f'{name} {n}', actions, len(actions) - 1, **kw)
    yield case(f'{name}: past the end', prefix + steps + [H()], None, **kw)


def cases():
    start = [REGISTER, TALK]
    for stage in (20, 10, 0):
        yield from walk(f'stage {stage}', start, C(3), stage=stage)
    yield from walk('stage 20, full', start, C(3), stage=20, freeSlots=0)
    yield from walk('complete', start, C(3), stage=100)
    yield case('unregistered', start + C(3), 4, registered=False)
    yield case('null npc', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': [None]}], 1)
    yield case('null npc: to the end', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': [None]}] + C(3), 4)
