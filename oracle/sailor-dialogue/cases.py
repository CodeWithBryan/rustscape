"""Cases for sailor-dialogue: what the original SailorDialogue (FremennikSailorDialogue.kt) does, recorded by
oracle/sailor-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, attrs, male, the inventory, `room`) plus the
quest kit's `questDefinitions` (The Fremennik Trials, base-only by its constructor values) and `questStages`.
Actions: `register` (the dialogue), `openId` (Talk-to), `handle` (Continue).
"""

CLASS = 'content.region.fremennik.rellekka.quest.thefremenniktrials.SailorDialogue'
# FremennikTrials by its constructor values, a base-only quest (docs/fremennik-trials.md); the dialogue reads none.
DEFINITION = ['THE_FREMENNIK_TRIALS', 64, 63, 3, 347, 0, 1, 10]
NPC = 1385
INDEX = 64
BALLAD, FLOWER = 3699, 3698

NEEDED_EVENTS = ['gameSetAttribute', 'ContentAPI.removeItem', 'ContentAPI.addItem']

REGISTER = {'op': 'register', 'class': CLASS}
TALK = {'op': 'openId', 'key': NPC, 'npc': 0}
LOW = {str(s): 1 for s in range(24)}


def H(b):
    return {'op': 'handle', 'b': b}


def C(n):
    """n Continues."""
    return [H(1)] * n


def case(name, actions, sweep=None, stage=10, attrs=None, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', [NPC])
    out['questClasses'] = []
    out['questDefinitions'] = [DEFINITION]
    out['questStages'] = {str(INDEX): stage}
    out.setdefault('questPoints', 10)
    out.setdefault('levels', LOW)
    out['attrs'] = attrs or {}
    out.setdefault('questRandom', [0])
    return out, sweep


def cases():
    start = [REGISTER, TALK]
    yield case('nothing to say', start + C(1), 1)
    yield case('nothing to say: sigmund-started false', start, 1, attrs={'sigmund-started': False})
    # sigmund-started: the flower, the ballad deal (incrementAttribute).
    flower = {'sigmund-started': True}
    yield case('the flower', start, 1, attrs=flower)
    yield case('the flower: the story', start + C(4), None, attrs=flower)
    deal = start + C(8)
    yield case('the flower: the deal', deal, len(deal) - 1, attrs=flower)
    yield case('the flower: the deal, steps 1', deal, len(deal) - 1, attrs={'sigmund-started': True, 'sigmund-steps': 1})
    yield case('the flower: the end', deal + C(1), None, attrs=flower)
    yield case('sigmund-steps 2: the ballad', start + C(2), 1, attrs={'sigmund-started': True, 'sigmund-steps': 2})
    yield case('sigmund-steps 2 alone', start + C(1), 1, attrs={'sigmund-steps': 2})
    yield case('sigmund returning', start + C(3), 1, attrs={'sigmundreturning': True, 'sigmund-steps': 2})
    yield case('the flower held', start + C(3), 1, inventory={str(FLOWER): 1}, attrs={'sigmundreturning': True})
    yield case('the flower held: the end', start + C(4), None, inventory={str(FLOWER): 1})
    yield case('the ballad', start + C(1), 1, inventory={str(BALLAD): 1}, room=1)
    yield case('the ballad: the end', start + C(2), None, inventory={str(BALLAD): 1}, room=1)
    yield case('the ballad: no room', start + C(1), None, inventory={str(BALLAD): 1}, room=0)
    yield case('the ballad and the flower', start + C(1), None, inventory={str(BALLAD): 1, str(FLOWER): 1}, room=1,
               attrs={'sigmund-started': True})
    yield case('a woman', start + C(2), None, attrs=flower, male=False)
