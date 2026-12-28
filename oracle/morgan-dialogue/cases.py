"""Cases for morgan-dialogue: what the original MorganDialogue does, recorded by oracle/morgan-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs) plus the quest kit's `questClasses`
(VampireSlayer, registered through ClassScanner's QUEST branch) and `questStages`. Actions: `register` (the dialogue),
`openId` (Talk-to), `openArgs` (a null NPC), `handle` (Continue; an option is its button).
`sweep` is the index of an action whose recorded calls each fail once in turn, or None.
"""

CLASS = 'content.region.misthalin.draynor.dialogue.MorganDialogue'
QUEST = 'content.region.misthalin.draynor.quest.vampire.VampireSlayer'
NPC = 755
INDEX = 30            # VampireSlayer's index

NEEDED_EVENTS = ['setVarp']

REGISTER = {'op': 'register', 'class': CLASS}
TALK = {'op': 'openId', 'key': NPC, 'npc': 0}


def H(b=1):
    return {'op': 'handle', 'b': b}


def O(n):
    """Option n of an options interface: its button n + 1 (the interpreter passes buttonId - 1)."""
    return H(n + 1)


def C(n):
    """n Continues."""
    return [H(1)] * n


def case(name, actions, sweep=None, stage=0, registered=True, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', [NPC])
    out['questClasses'] = [QUEST] if registered else []
    out['questStages'] = {str(INDEX): stage}
    return out, sweep


def cases():
    start = [REGISTER, TALK]
    # Not started: the plea, the village's story and the three options.
    yield case('not started: plea', start, 1)
    yield case('not started: the problem', start + C(1), 2)
    yield case('not started: the story', start + C(2), 3)
    menu = start + C(3)
    yield case('not started: the options', menu, len(menu) - 1)
    yield case('declined', menu + [O(1)], len(menu))
    yield case('declined: the end', menu + [O(1), H()], len(menu) + 1)
    yield case('declined: after the end', menu + [O(1), H(), H()], None)
    for option in (2, 3):
        chosen = menu + [O(option)]
        yield case(f'option {option}', chosen, len(chosen) - 1)
        yield case(f'option {option}: Dr Harlow', chosen + C(1), len(chosen))
        yield case(f'option {option}: the old soak', chosen + C(2), len(chosen) + 1)
        yield case(f'option {option}: look him up', chosen + C(3), len(chosen) + 2)
        yield case(f'option {option}: the start', chosen + C(4), len(chosen) + 3)
        yield case(f'option {option}: after the start', chosen + C(5), None)
    yield case('an unknown button', menu + [H(9)], len(menu))
    yield case('an unknown button, then Continue', menu + [H(9), H()], None)
    # Started: the question and the answer.
    for stage in (10, 20, 30):
        yield case(f'stage {stage}: question', start, 1, stage=stage)
        yield case(f'stage {stage}: to the end', start + C(3), 3, stage=stage)
        yield case(f'stage {stage}: after the end', start + C(4), None, stage=stage)
    # Complete: the thanks.
    yield case('complete: slain', start, 1, stage=100)
    yield case('complete: thanks', start + C(1), 2, stage=100)
    yield case('complete: the end', start + C(2), 2, stage=100)
    # Other stages: nothing shown (the open still answers true).
    for stage in (1, 15, 40, 99, 101, -1):
        yield case(f'stage {stage}: nothing', start, 1, stage=stage)
        yield case(f'stage {stage}: Continue', start + [H()], None, stage=stage)
    yield case('unregistered', start, 1, registered=False)
    yield case('null npc', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': [None]}], 1)
    yield case('null npc: Continue', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': [None]}, H()], None)
