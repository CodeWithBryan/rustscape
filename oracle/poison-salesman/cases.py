"""Cases for poison-salesman: what the original PoisonSalesman (PoisonSalesman.kt) does, recorded by
oracle/poison-salesman/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, attrs, male, the inventory, `room`) plus the
quest kit's `questDefinitions` (The Fremennik Trials, base-only by its constructor values) and `questStages`.
Actions: `register` (the dialogue), `openId` (Talk-to), `handle` (Continue; an options button is 2, 3, ...).
"""

CLASS = 'content.region.fremennik.rellekka.quest.thefremenniktrials.PoisonSalesman'
# FremennikTrials by its constructor values, a base-only quest (docs/fremennik-trials.md).
DEFINITION = ['THE_FREMENNIK_TRIALS', 64, 63, 3, 347, 0, 1, 10]
NPC = 820
INDEX = 64
KEG, COINS, POT = 3712, 995, 1812
MURDER = ['MURDER_MYSTERY', 93, 92, 3, 192, 0, 1, 2]
MURDER_INDEX = 93

NEEDED_EVENTS = ['ContentAPI.setAttribute', 'add', 'remove', 'containsItem', 'ContentAPI.inInventory']

REGISTER = {'op': 'register', 'class': CLASS}
TALK = {'op': 'openId', 'key': NPC, 'npc': 0}
LOW = {str(s): 1 for s in range(24)}


def H(b):
    return {'op': 'handle', 'b': b}


def C(n):
    """n Continues."""
    return [H(1)] * n


def case(name, actions, sweep=None, stage=10, murder=0, attrs=None, registered=True, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', [NPC])
    out['questClasses'] = []
    out['questDefinitions'] = [DEFINITION, MURDER] if registered else []
    out['questStages'] = {str(INDEX): stage, str(MURDER_INDEX): murder}
    out.setdefault('questPoints', 10)
    out.setdefault('levels', LOW)
    out['attrs'] = attrs or {}
    out.setdefault('questRandom', [0])
    out.setdefault('unstackable', [KEG, POT])
    out.setdefault('stackable', [COINS])
    return out, sweep


def cases():
    start = [REGISTER, TALK]
    yield case('the topics', start, 1)
    yield case('unregistered quests', start + [H(3)], 2, registered=False)
    yield case('a null NPC', [REGISTER, {'op': 'openId', 'key': NPC}], 1)
    trials = start + [H(3)]
    yield case('trials: before the quest', trials + C(1), 2, stage=0)
    yield case('trials: before the quest: the end', trials + C(2), None, stage=0)
    yield case('trials: after stage 30', trials + C(2), 2, stage=31)
    yield case('trials: a negative stage', trials + C(2), None, stage=-1)
    yield case('trials: the pitch', trials + C(11), None)
    yield case('trials: the pitch at stage 30', trials + C(31), None, stage=30)
    offer = trials + C(33)
    yield case('trials: the offer', offer, None)
    rich = {str(COINS): 300}
    yield case('trials: yes', offer + [H(2), H(1)], len(offer) + 1, inventory=rich)
    yield case('trials: yes: the end', offer + [H(2), H(1), H(1)], None, inventory=rich)
    yield case('trials: yes, exactly 250', offer + [H(2), H(1)], None, inventory={str(COINS): 250})
    yield case('trials: yes, too poor', offer + [H(2)] + C(3), None, inventory={str(COINS): 249})
    yield case('trials: yes, no room', offer + [H(2), H(1)], None, inventory=rich, room=0)
    yield case('trials: no', offer + [H(3)] + C(1), None, inventory=rich)
    yield case('trials: a third button', offer + [H(4), H(1)], None)
    murder = start + [H(2)]
    yield case('murder: not started', murder + C(1), 1, murder=0)
    yield case('murder: complete', murder + C(1), None, murder=100)
    yield case('murder: another stage', murder + C(1), None, murder=2)
    m1 = murder + C(2)
    yield case('murder: the topics', m1, len(m1) - 1, murder=1)
    yield case('murder: the topics with the pot', m1, None, murder=1, inventory={str(POT): 1})
    yield case('murder: the poison', m1 + [H(2)] + C(9), None, murder=1)
    yield case('murder: who bought it', m1 + [H(3)] + C(4), len(m1) + 4, murder=1)
    yield case('murder: who bought it: the end', m1 + [H(3)] + C(5), None, murder=1)
    yield case('murder: buy some', m1 + [H(4)] + C(5), None, murder=1)
    yield case('murder: the pot', m1 + [H(5)] + C(6), None, murder=1, inventory={str(POT): 1})
    yield case('a third button on the topics', start + [H(4), H(1)], None)
