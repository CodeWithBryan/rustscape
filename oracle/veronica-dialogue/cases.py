"""Cases for veronica-dialogue: what the original VeronicaDialogue does, recorded by
oracle/veronica-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs) plus the quest kit's `questClasses`
(ErnestTheChicken, registered through ClassScanner's QUEST branch) and `questStages`. Actions: `register` (the
dialogue), `openId` (Talk-to), `openArgs` (a null NPC), `handle` (Continue; an option is its button).
`sweep` is the index of an action whose recorded calls each fail once in turn, or None.
"""

CLASS = 'content.region.misthalin.draynor.dialogue.VeronicaDialogue'
QUEST = 'content.region.misthalin.draynor.quest.ernest.ErnestTheChicken'
NPC = 285
INDEX = 19            # ErnestTheChicken's index

NEEDED_EVENTS = ['setVarbit']

REGISTER = {'op': 'register', 'class': CLASS}
TALK = {'op': 'openId', 'key': NPC, 'npc': 0}


def H(b=1):
    return {'op': 'handle', 'b': b}


def O(n):
    """Option n of an options interface: its button n + 1."""
    return H(n + 1)


def C(n):
    return [H(1)] * n


def case(name, actions, sweep=None, stage=0, registered=True, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', [NPC])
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
    menu = start + C(1)
    yield from walk('stage 0: the menu', start, C(1))
    yield from walk('stage 0: help', menu, [O(1)] + C(6))
    yield from walk('stage 0: kill', menu, [O(2)] + C(2))
    yield case('stage 0: an unknown button', menu + [H(9)], 2)
    yield case('stage 0: an unknown button, Continue', menu + [H(9), H()], 3)
    yield from walk('stage 10', start, C(2), stage=10)
    yield from walk('stage 20', start, C(8), stage=20)
    yield from walk('stage 100', start, C(3), stage=100)
    for stage in (5, 15, 30, 99, -1):
        yield from walk(f'stage {stage}: nothing', start, C(1), stage=stage)
    # Started in the dialogue, then the stage read again: 10's branch.
    yield case('started, then Continue', menu + [O(1)] + C(6), None)
    yield case('unregistered', start, 1, registered=False)
    yield case('unregistered: Continue', start + [H()], 2, registered=False)
    yield case('null npc', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': [None]}], 1)
    yield case('null npc: Continue', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': [None]}, H()], 2)
