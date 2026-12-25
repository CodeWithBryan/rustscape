"""Cases for talk-to-chief-dialogue: what the original TalkToChiefDialogue (TalkToChiefDialogue.kt) does, recorded by
oracle/talk-to-chief-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, attrs, male, the inventory, `room`) plus the
quest kit's `questDefinitions` (The Fremennik Trials, base-only by its constructor values) and `questStages`.
Actions: `register` (the dialogue), `openId` (Talk-to), `handle` (Continue).
"""

CLASS = 'content.region.fremennik.rellekka.dialogue.TalkToChiefDialogue'
# FremennikTrials by its constructor values, a base-only quest (docs/fremennik-trials.md).
DEFINITION = ['THE_FREMENNIK_TRIALS', 64, 63, 3, 347, 0, 1, 10]
NPC = 1307
CITIZENS = [1307, 1306, 1314, 1312, 1308, 1309, 1313]
INDEX = 64

NEEDED_EVENTS = []

REGISTER = {'op': 'register', 'class': CLASS}
TALK = {'op': 'openId', 'key': NPC, 'npc': 0}
LOW = {str(s): 1 for s in range(24)}


def H(b):
    return {'op': 'handle', 'b': b}


def C(n):
    """n Continues."""
    return [H(1)] * n


def case(name, actions, sweep=None, stage=10, attrs=None, registered=True, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', [NPC])
    out['questClasses'] = []
    out['questDefinitions'] = [DEFINITION] if registered else []
    out['questStages'] = {str(INDEX): stage}
    out.setdefault('questPoints', 10)
    out.setdefault('levels', LOW)
    out['attrs'] = attrs or {}
    out.setdefault('questRandom', [0])
    return out, sweep


def cases():
    yield case('not started', [REGISTER, TALK], 1, stage=0)
    yield case('not started: the end', [REGISTER, TALK, H(1)], None, stage=0)
    yield case('started', [REGISTER, TALK, H(1)], None)
    yield case('complete', [REGISTER, TALK], 1, stage=100)
    yield case('complete: the reply', [REGISTER, TALK, H(1)], 2, stage=100)
    yield case('complete: the end', [REGISTER, TALK, H(1), H(1)], None, stage=100)
    for npc in CITIZENS[1:]:
        yield case(f'npc {npc}, complete', [REGISTER, {'op': 'openId', 'key': npc, 'npc': 0}, H(1), H(1)], None,
                   stage=100, npcs=[npc])
    yield case('unregistered quest', [REGISTER, TALK], 1, registered=False)
    yield case('a null NPC', [REGISTER, {'op': 'openId', 'key': NPC}], 1)
