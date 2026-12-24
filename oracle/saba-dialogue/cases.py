"""Cases for saba-dialogue: what the original SabaDialogue and SabaDialogueFile do, recorded by
oracle/saba-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, attrs, male) plus the quest kit's
`questClasses` (DeathPlateau, registered through ClassScanner's QUEST branch) and `questStages`. Actions:
`register` (the dialogue), `openId` (Talk-to), `openArgs` (a null NPC), `handle` (Continue; an option is its
button). `sweep` is the index of an action whose recorded calls each fail once in turn, or None.
"""

CLASS = 'content.region.asgarnia.trollheim.dialogue.SabaDialogue'
QUEST = 'content.region.asgarnia.burthorpe.quest.deathplateau.DeathPlateau'
NPC = 1070
INDEX = 44            # DeathPlateau's index

NEEDED_EVENTS = ['setVarp']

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
    for stage in [0, 18]:
        yield case(f'stage {stage}: greeting', start, 1, stage=stage)
        yield case(f'stage {stage}: leave me alone', start + C(2), 2, stage=stage)
    yield case('the quest unregistered', start + [H(1)], 2, registered=False)
    for stage in [19, 20, 21, 26, 27, 100]:
        yield case(f'stage {stage}: the file', start, 1, stage=stage)
        walk = start + C(4)
        yield case(f'stage {stage}: on', walk, len(walk) - 1, stage=stage)
        yield case(f'stage {stage}: after', walk + C(2), None, stage=stage)
    for opt in [1, 2, 3]:
        yield case(f'stage 19: topic {opt}', start + C(2) + [O(opt)], 3, stage=19)
        yield case(f'stage 19: topic {opt} on', start + C(2) + [O(opt)] + C(3), None, stage=19)
    sherpa = start + C(2) + [O(2)] + C(12)
    yield case('stage 19: the Sherpa', sherpa, len(sherpa) - 1, stage=19)
    yield case('stage 19: the Sherpa, then talk', sherpa + C(1) + [TALK] + C(1), len(sherpa) + 2, stage=19)
    yield case('no npc', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': [None]}], None)
    yield case('no npc at stage 19', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': [None]}], None, stage=19)
