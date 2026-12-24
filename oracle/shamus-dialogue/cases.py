"""Cases for shamus-dialogue: what the original ShamusDialogue does, recorded by oracle/shamus-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, male) plus the quest kit's `questDefinitions`
(Lost City by its constructor values: the dialogue reaches no member LostCity overrides) and `questStages`. Actions:
`register` (the dialogue), `openId` (Talk-to), `handle` (Continue). The stage band is read on every Continue.
"""

CLASS = 'content.region.misthalin.lumbridge.quest.lostcity.ShamusDialogue'
LOST_CITY = ['LOST_CITY', 83, 82, 3, 147, 0, 1, 6]
INDEX = 83
NPC = 654

NEEDED_EVENTS = ['setVarp', 'dialoguePlayer', 'disappearShamus', 'male']

REGISTER = {'op': 'register', 'class': CLASS}
TALK = {'op': 'openId', 'key': NPC, 'npc': 0}
START = [REGISTER, TALK]


def H(b):
    return {'op': 'handle', 'b': b}


def C(n):
    return [H(1)] * n


def case(name, actions, sweep=None, stage=0, registered=True, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', [NPC])
    out['questDefinitions'] = [LOST_CITY] if registered else []
    out['questStages'] = {str(INDEX): stage}
    return out, sweep


def cases():
    yield case('hello', START, 1)
    for stage in (0, 10, 20, 21, 5, 100, 101):
        presses = 13 if stage == 10 else 3
        path = START + C(presses)
        yield case(f'stage {stage}', path, len(path) - 1, stage=stage)
        yield case(f'stage {stage}: past the end', path + C(2), None, stage=stage)
        if stage not in (0, 10):
            yield case(f'stage {stage}: female', path, None, stage=stage, male=False)
    yield case('stage 10: then talk again', START + C(13) + [TALK] + C(3), None, stage=10)
    yield case('stage 10: other buttons', START + [H(2), H(3), H(4)] + C(10), None, stage=10)
    yield case('the quest unregistered', START + C(1), 1, registered=False)
    # Stage 10's later steps read with the quest at 0: the 0 band's `when` matches no step past 2.
    yield case('stage 10 path at stage 0', START + C(6), None, stage=0)
