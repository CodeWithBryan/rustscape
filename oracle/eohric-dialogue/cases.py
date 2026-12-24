"""Cases for eohric-dialogue: what the original EohricDialogue and EohricDialogueFile do, recorded by
oracle/eohric-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, attrs, male) plus the quest kit's
`questClasses` (DeathPlateau, registered through ClassScanner's QUEST branch) and `questStages`. Actions:
`register` (the dialogue), `openId` (Talk-to), `openArgs` (a null NPC), `handle` (Continue; an option is its
button). `sweep` is the index of an action whose recorded calls each fail once in turn, or None.
"""

CLASS = 'content.region.asgarnia.burthorpe.dialogue.EohricDialogue'
QUEST = 'content.region.asgarnia.burthorpe.quest.deathplateau.DeathPlateau'
NPC = 1080
INDEX = 44            # DeathPlateau's index

NEEDED_EVENTS = ['setAttribute', 'setVarp']

REGISTER = {'op': 'register', 'class': CLASS}
TALK = {'op': 'openId', 'key': NPC, 'npc': 0}


def H(b):
    return {'op': 'handle', 'b': b}


def O(n):
    """Option n of an options interface: its button n + 1 (the first line is the title)."""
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
    # Before stage 5: the castle talk.
    for stage in [0, 1, 4]:
        yield case(f'stage {stage}: greeting', start, 1, stage=stage)
    yield case('the quest unregistered', start + [H(1)], 2, registered=False)
    yield case('castle: options', start + C(2), 2)
    yield case('castle: what is this place', start + C(2) + [O(1)], 3)
    yield case('castle: no doubt', start + C(2) + [O(1)] + C(2), 4)
    yield case('castle: the prince', start + C(2) + [O(1)] + C(2) + [O(1)], 5)
    yield case('castle: the prince and back', start + C(2) + [O(1)] + C(2) + [O(1)] + C(2), 6)
    yield case('castle: goodbye from the prince', start + C(2) + [O(1)] + C(2) + [O(2)] + C(1), 5)
    yield case('castle: outfit', start + C(2) + [O(2)] + C(1), 3)
    yield case('castle: goodbye', start + C(2) + [O(3)] + C(1), 3)
    yield case('castle: button 4', start + C(2) + [H(5)] + C(1), 3)
    # The file: stages 5 to 12, then nothing past it.
    for stage in [5, 9, 10, 11, 12, 13, 26]:
        yield case(f'stage {stage}: the file', start, 1, stage=stage)
        yield case(f'stage {stage}: hi', start + C(1), 2, stage=stage)
        yield case(f'stage {stage}: on', start + C(2), 2, stage=stage)
    for stage in [5, 10]:
        for opt in [1, 2, 3]:
            yield case(f'stage {stage}: topic {opt}', start + C(2) + [O(opt)], 3, stage=stage)
            yield case(f'stage {stage}: topic {opt} on', start + C(2) + [O(opt)] + C(5), None, stage=stage)
    guard = start + C(2) + [O(1)] + C(4)
    yield case('stage 5: Harold named', guard, len(guard) - 1, stage=5)
    yield case('stage 5: Harold named, then talk', guard + C(1) + [TALK] + C(1), len(guard) + 2, stage=5)
    yield case('stage 7: Harold named', guard, len(guard) - 1, stage=7, attrs={'deathplateau:jumpStage': 4})
    for stage in [11, 12]:
        walk = start + C(5)
        yield case(f'stage {stage}: to the end', walk, len(walk) - 1, stage=stage)
        yield case(f'stage {stage}: after the end', walk + C(2), None, stage=stage)
    yield case('no npc', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': [None]}], None)
    yield case('no npc at stage 5', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': [None]}], None, stage=5)
