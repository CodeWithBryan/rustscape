"""Cases for grubfoot-dialogue: what the original GrubfootDialogue does, recorded by oracle/grubfoot-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs) plus the quest kit's `questDefinitions`
(Goblin Diplomacy, base-only by its constructor values) and `questStages`. Actions: `register` (the dialogue),
`openId` (Talk-to), `openArgs`, `handle` (Continue). `sweep` is the index of an action whose recorded calls each fail
once in turn, or None.
"""

CLASS = 'content.region.asgarnia.goblinvillage.quest.goblindiplomacy.GrubfootDialogue'
# GoblinDiplomacy by its constructor values (no configs), a base-only quest (docs/goblin-diplomacy.md).
DEFINITION = ['GOBLIN_DIPLOMACY', 20, 19, 5]
INDEX = 20
IDS = [4495, 4497, 4498, 4496]

NEEDED_EVENTS = []

REGISTER = {'op': 'register', 'class': CLASS}


def H(b=1):
    return {'op': 'handle', 'b': b}


def C(n):
    return [H()] * n


def case(name, actions, sweep=None, stage=0, registered=True, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', IDS + [4493])
    out['questClasses'] = []
    out['questDefinitions'] = [DEFINITION] if registered else []
    out['questStages'] = {str(INDEX): stage}
    return out, sweep


def walk(name, prefix, steps, **kw):
    for n in range(len(steps) + 1):
        actions = prefix + steps[:n]
        yield case(f'{name} {n}', actions, len(actions) - 1, **kw)
    yield case(f'{name}: past the end', prefix + steps + [H()], None, **kw)


def cases():
    for i, npc in enumerate(IDS):
        talk = [REGISTER, {'op': 'openId', 'key': npc, 'npc': i}]
        for stage, steps in [(0, 3), (10, 3), (20, 6), (30, 6), (100, 4), (40, 3), (-1, 3)]:
            if i and stage not in (0, 20, 100):
                continue
            yield from walk(f'grubfoot {npc}: stage {stage}', talk, C(steps), stage=stage)
    talk = [REGISTER, {'op': 'openId', 'key': 4495, 'npc': 0}]
    yield case('unregistered quest', talk, 1, registered=False)
    yield case('null npc', [REGISTER, {'op': 'openArgs', 'key': 4495, 'args': [None]}], 1)
    yield case('stage 20, closed and reopened', talk + C(2) + [{'op': 'close'}] + talk[1:] + C(1), None, stage=20)
