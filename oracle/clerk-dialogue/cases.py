"""Cases for clerk-dialogue: what the original ClerkDialogue does, recorded by oracle/clerk-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, `male`) plus the quest kit's `questClasses`
(PlagueCity, registered through ClassScanner's QUEST branch) and `questStages`. Actions: `register` (the dialogue),
`openId` (Talk-to), `handle` (Continue; an option is its button).
"""

CLASS = 'content.region.kandarin.ardougne.quest.plaguecity.dialogue.ClerkDialogue'
QUEST = 'content.region.kandarin.ardougne.quest.plaguecity.PlagueCity'
NPC = 713
INDEX = 98            # PlagueCity's index

NEEDED_EVENTS = ['male', 'newNpc']

REGISTER = {'op': 'register', 'class': CLASS}
TALK = {'op': 'openId', 'key': NPC, 'npc': 0}


def H(b):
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
    out['questClasses'] = [QUEST] if registered else []
    out['questStages'] = {str(INDEX): stage}
    return out, sweep


def cases():
    start = [REGISTER, TALK]
    yield case('the quest unregistered', start + C(1), 1, registered=False)
    for stage in (0, 11, 12):
        topics = start + C(1)
        yield case(f'stage {stage}: the questions', topics, 2, stage=stage)
        n = 3 if stage > 11 else 2
        door = 2 if stage > 11 else 1
        yield case(f'stage {stage}: just looking', topics + [O(n)] + C(1), None, stage=stage)
        through = topics + [O(door)] + C(4)
        yield case(f'stage {stage}: who is through the door', through, len(through) - 1, stage=stage)
        menu = through + C(1)
        yield case(f'stage {stage}: not to be disturbed', menu, len(menu) - 1, stage=stage)
        yield case(f'stage {stage}: leave him alone', menu + [O(n - 1)] + C(1), None, stage=stage)
        yield case(f'stage {stage}: when available', menu + [O(n)] + C(2), None, stage=stage)
        if stage > 11:
            urgent = menu + [O(1)] + C(3)
            yield case(f'stage {stage}: urgent from the door', urgent, len(urgent) - 1, stage=stage)
            yield case(f'stage {stage}: urgent from the door: the end', urgent + C(1), None, stage=stage)
    perm = start + C(1) + [O(1)] + C(2)
    yield case('stage 12: permission', perm, len(perm) - 1, stage=12)
    yield case('stage 12: try asking them', perm + [O(1)] + C(1), None, stage=12)
    run = perm + [O(2)] + C(2)
    yield case('stage 12: run everything', run, len(run) - 1, stage=12)
    yield case('stage 12: run everything: try asking', run + [O(1)] + C(1), None, stage=12)
    yield case('stage 12: run everything: Bravek anyway', run + [O(2)] + C(3), None, stage=12)
    urgent = perm + [O(3)] + C(2)
    yield case('stage 12: urgent', urgent, len(urgent) - 1, stage=12)
    yield case('stage 12: urgent: a lady', urgent, len(urgent) - 1, stage=12, male=False)
    yield case('stage 12: urgent: Bravek agrees', urgent + C(1), len(urgent), stage=12)
    yield case('stage 12: urgent: the end', urgent + C(2), None, stage=12)
    yield case('stage 12: urgent: a Continue after the end', urgent + C(3), None, stage=12)
    for stage in (13, 14, 100):
        yield case(f'stage {stage}: Bravek will see you', start + C(2), 1, stage=stage)
