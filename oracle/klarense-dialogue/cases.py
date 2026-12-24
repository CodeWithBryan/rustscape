"""Cases for klarense-dialogue: what the original KlarenseDialogue does, recorded by
oracle/klarense-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (`inventory`) plus the quest kit's `questClasses`
(DragonSlayer), `questStages` and the saved quest data's `dsAttributes`. Actions: `register`, `openId` (Talk-to,
optionally with a second argument), `handle` (Continue; an option is its button).
"""

CLASS = 'content.region.asgarnia.portsarim.dialogue.KlarenseDialogue'
QUEST = 'content.region.misthalin.varrock.quest.dragonslayer.DragonSlayer'
NPC = 744
INDEX = 18
COINS = 995

NEEDED_EVENTS = ['dsAttribute', 'setDsAttribute', 'containsItem', 'remove']

REGISTER = {'op': 'register', 'class': CLASS}
TALK = {'op': 'openId', 'key': NPC, 'npc': 0}
GANGPLANK = {'op': 'openArgs', 'key': NPC, 'args': [{'npc': 0}, True]}


def H(b):
    return {'op': 'handle', 'b': b}


def O(n):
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
    talk = [REGISTER, TALK]
    yield case('the quest unregistered', talk, 1, registered=False)
    for stage in (0, 20, 100):
        yield case(f'stage {stage}: the gangplank', [REGISTER, GANGPLANK] + C(2), 1, stage=stage)
    for stage in (0, 20, 40):
        yield case(f'stage {stage}: the ship bought already', talk + C(2), 1, stage=stage, dsAttributes=['ship'])
    yield case('stage 0: the topics', talk + C(1), 1)
    yield case('stage 0: seaworthy', talk + C(1) + [O(0)] + C(3), None)
    yield case('stage 0: damaged', talk + C(1) + [O(1)] + C(6), None)
    yield case('stage 0: never mind', talk + C(1) + [O(2)] + C(2), None)
    deal = talk + C(10)
    yield case('stage 20: bought', deal + C(3), len(deal), stage=20, inventory={str(COINS): 2000})
    yield case('stage 20: too few coins', deal + C(3), len(deal), stage=20, inventory={str(COINS): 1999})
    yield case('stage 100: not my ship', talk + C(5), 1, stage=100)
