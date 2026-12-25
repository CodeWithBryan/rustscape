"""Cases for thora-dialogue: what the original ThoraDialogue (ThoraDialogue.kt) does, recorded by
oracle/thora-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, attrs, male, the inventory, `room`) plus the
quest kit's `questDefinitions` (The Fremennik Trials, base-only by its constructor values) and `questStages`.
Actions: `register` (the dialogue), `openId` (Talk-to), `handle` (Continue; an options button is 2, 3, ...).
"""

CLASS = 'content.region.fremennik.rellekka.quest.thefremenniktrials.ThoraDialogue'
# FremennikTrials by its constructor values, a base-only quest (docs/fremennik-trials.md).
DEFINITION = ['THE_FREMENNIK_TRIALS', 64, 63, 3, 347, 0, 1, 10]
NPC = 1300
INDEX = 64
COCKTAIL, NOTE = 3707, 3709

NEEDED_EVENTS = ['setAttribute', 'add', 'remove', 'openShop']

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
    out.setdefault('unstackable', [COCKTAIL, NOTE])
    return out, sweep


def cases():
    start = [REGISTER, TALK]
    yield case('not started', start + C(6), 6, stage=0)
    yield case('started: the end', start + C(7), None)
    yield case('unregistered quest', start, 1, registered=False)
    yield case('a null NPC', [REGISTER, {'op': 'openId', 'key': NPC}], 1)
    yield case('steps 12: the chain', start + C(19), 19, attrs={'sigmund-steps': 12})
    yield case('steps 12: the end', start + C(20), None, attrs={'sigmund-steps': 12})
    yield case('steps 13', start + C(3), None, attrs={'sigmund-steps': 13})
    yield case('steps mistyped', start, 1, attrs={'sigmund-steps': 'x'})
    yield case('returning', start + C(2), None, attrs={'sigmundreturning': True})
    yield case('the note', start + C(1), 1, inventory={str(NOTE): 1}, attrs={'sigmund-steps': 14})
    yield case('the note: the end', start + C(5), None, inventory={str(NOTE): 1})
    yield case('the note, no room', start + C(1), None, inventory={str(NOTE): 1}, room=0)
    yield case('the cocktail', start + C(9), None, inventory={str(COCKTAIL): 1})
    yield case('the cocktail: the end', start + C(10), None, inventory={str(COCKTAIL): 1})
    done = {'fremennikname': 'Jikkal'}
    yield case('complete', start, 1, stage=100, attrs=done)
    yield case('complete: the choice', start + C(3), None, stage=100, attrs=done)
    yield case('complete: the shop', start + C(3) + [H(2)], 1 + 3 + 1, stage=100, attrs=done)
    yield case('complete: the shop: the end', start + C(3) + [H(2), H(1)], None, stage=100, attrs=done)
    yield case('complete: no thanks', start + C(3) + [H(3)] + C(2), None, stage=100)
    yield case('complete: a third button', start + C(3) + [H(4), H(1)], None, stage=100)
    yield case('complete: name mistyped', start, 1, stage=100, attrs={'fremennikname': 3})
