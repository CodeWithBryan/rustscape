"""Cases for oracle-dialogue: what the original OracleDialogue does, recorded by oracle/oracle-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world plus the quest kit's `questClasses` (DragonSlayer)
and `questStages`. Actions: `register`, `openId` (Talk-to), `handle` (Continue).
"""

CLASS = 'content.region.asgarnia.dialogue.OracleDialogue'
QUEST = 'content.region.misthalin.varrock.quest.dragonslayer.DragonSlayer'
NPC = 746
INDEX = 18

NEEDED_EVENTS = []

REGISTER = {'op': 'register', 'class': CLASS}
TALK = {'op': 'openId', 'key': NPC, 'npc': 0}


def H(b):
    return {'op': 'handle', 'b': b}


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
    talk = [REGISTER, TALK]
    yield case('the quest unregistered', talk, 1, registered=False)
    yield case('stage 20: the riddle', talk + C(4), 1, stage=20)
    for stage in (0, 10, 30, 100):
        yield case(f'stage {stage}: the saying', talk + C(3), 1, stage=stage)
