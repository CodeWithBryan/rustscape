"""Cases for fisherman-dialogue: what the original FishermanDialogue (FishermanDialogue.kt) does, recorded by
oracle/fisherman-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, attrs, male, the inventory, `room`) plus the
quest kit's `questDefinitions` (The Fremennik Trials, base-only by its constructor values) and `questStages`.
Actions: `register` (the dialogue), `openId` (Talk-to), `handle` (Continue).
"""

CLASS = 'content.region.fremennik.rellekka.quest.thefremenniktrials.FishermanDialogue'
# FremennikTrials by its constructor values, a base-only quest (docs/fremennik-trials.md).
DEFINITION = ['THE_FREMENNIK_TRIALS', 64, 63, 3, 347, 0, 1, 10]
NPC = 1302
INDEX = 64
MAP, FISH = 3704, 3703

NEEDED_EVENTS = ['gameSetAttribute', 'ContentAPI.removeItem', 'ContentAPI.addItem']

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
    start = [REGISTER, TALK]
    yield case('not complete', start + C(1), 1)
    yield case('not complete: the end', start + C(2), None)
    yield case('not started', start + C(2), None, stage=0)
    yield case('complete', start + C(1), 1, stage=100, attrs={'fremennikname': 'Ralkar'})
    yield case('complete: the end', start + C(2), None, stage=100, attrs={'fremennikname': 'Ralkar'})
    yield case('complete, a woman', start + C(2), None, stage=100, attrs={'fremennikname': 'Ralkar'}, male=False)
    yield case('complete, no name', start + C(2), None, stage=100)
    yield case('unregistered quest', start, 1, registered=False)
    fish = {'sigmund-steps': 7}
    yield case('steps 7: the fish', start, 1, attrs=fish)
    deal = start + C(7)
    yield case('steps 7: the deal', deal, len(deal) - 1, attrs=fish)
    yield case('steps 7: the end', deal + C(1), None, attrs=fish)
    yield case('steps 8: the map', start + C(2), 1, attrs={'sigmund-steps': 8})
    yield case('steps 6', start + C(2), None, attrs={'sigmund-steps': 6})
    yield case('sigmund returning', start + C(2), 1, attrs={'sigmundreturning': True, 'sigmund-steps': 8})
    yield case('the fish held', start + C(2), 1, inventory={str(FISH): 1}, attrs={'sigmundreturning': True})
    yield case('the map', start + C(1), 1, inventory={str(MAP): 1}, room=1)
    yield case('the map: the end', start + C(2), None, inventory={str(MAP): 1}, room=1)
    yield case('the map: no room', start + C(1), None, inventory={str(MAP): 1}, room=0)
    yield case('the map and the fish', start + C(1), None, inventory={str(MAP): 1, str(FISH): 1}, room=1)
