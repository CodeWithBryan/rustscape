"""Cases for lalli-dialogue: what the original LalliDialogue (LalliDialogue.kt) does, recorded by
oracle/lalli-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, attrs, male, the inventory, `room`) plus the
quest kit's `questDefinitions` (The Fremennik Trials, base-only by its constructor values) and `questStages`.
Actions: `register` (the dialogue), `openId` (Talk-to), `handle` (Continue; an options button is 2, 3, ...).
"""

CLASS = 'content.region.fremennik.rellekka.quest.thefremenniktrials.LalliDialogue'
# FremennikTrials by its constructor values, a base-only quest (docs/fremennik-trials.md).
DEFINITION = ['THE_FREMENNIK_TRIALS', 64, 63, 3, 347, 0, 1, 10]
NPC = 1270
INDEX = 64
FLEECE, COINS = 3693, 995

NEEDED_EVENTS = ['setAttribute', 'removeAttribute', 'add', 'freeSlots', 'removeItem', 'ContentAPI.addItem']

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
    out.setdefault('unstackable', [FLEECE])
    out.setdefault('stackable', [COINS])
    return out, sweep


STEW = ['lalliStewCabbageAdded', 'lalliStewOnionAdded', 'lalliStewPotatoAdded', 'lalliStewRockAdded']


def cases():
    start = [REGISTER, TALK]
    yield case('not started', start + C(1), 1, stage=0)
    yield case('unregistered quest', start, 1, registered=False)
    yield case('a null NPC', [REGISTER, {'op': 'openId', 'key': NPC}], 1)
    menu = start + C(7)
    yield case('started: the first lines', start + C(3), None)
    yield case('started: the choice', menu, None)
    yield case('started: other human', menu + [H(2)] + C(2), len(menu) + 1)
    yield case('started: other human: the end', menu + [H(2)] + C(3), None)
    yield case('started: clever', menu + [H(3)] + C(2), None)
    yield case('started: a present', menu + [H(4)] + C(2), None)
    yield case('started: a fourth button', menu + [H(5), H(1)], None)
    talked = {'fremtrials:askeladden-talkedto': True}
    yield case('the cunning plan', start + C(7), 7, attrs=talked)
    yield case('the cunning plan: the end', start + C(8), None, attrs=talked)
    yield case('the cunning plan before the quest', start + C(2), None, stage=0, attrs=talked)
    yield case('askeladden-talkedto mistyped', start, 1, attrs={'fremtrials:askeladden-talkedto': 5})
    whole = {k: True for k in STEW}
    yield case('the stew whole', start + C(4), 4, attrs=whole)
    yield case('the stew whole: the end', start + C(5), None, attrs=whole)
    for k in STEW:
        yield case(f'the stew: only {k}', start + C(2), None, attrs={k: True})
    yield case('the stew: three of four', start + C(1), None, attrs=dict(whole, lalliStewRockAdded=False))
    yield case('the stew mistyped', start, 1, attrs={'lalliStewOnionAdded': 'yes'})
    eaten = {'lalliEatStew': True}
    yield case('the soup eaten', start + C(3), None, attrs=eaten)
    yield case('the soup eaten: the fleece', start + C(5), 5, attrs=eaten)
    yield case('the soup eaten: the end', start + C(6), None, attrs=eaten)
    yield case('the soup eaten, no room', start + C(5), None, attrs=eaten, room=0)
    yield case('lalliEatStew mistyped', start, 1, attrs={'lalliEatStew': 2})
    yield case('the fleece given', start + C(3), None, attrs={'hasWool': True})
    yield case('hasWool mistyped', start, 1, attrs={'hasWool': 'w'})
    rich = {str(COINS): 1500}
    yield case('complete: the price', start + C(4), 4, stage=100, inventory=rich)
    yield case('complete: pay', start + C(6) + [H(2)], 7, stage=100, inventory=rich)
    yield case('complete: pay: the end', start + C(6) + [H(2)] + C(2), None, stage=100, inventory=rich)
    yield case("complete: don't pay", start + C(6) + [H(3)] + C(1), None, stage=100, inventory=rich)
    yield case('complete: a third button', start + C(6) + [H(4), H(1)], None, stage=100, inventory=rich)
    yield case('complete: too poor', start + C(7), None, stage=100, inventory={str(COINS): 999})
    yield case('complete with the stew', start + C(1), None, stage=100, attrs=whole)
