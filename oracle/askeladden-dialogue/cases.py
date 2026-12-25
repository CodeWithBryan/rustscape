"""Cases for askeladden-dialogue: what the original AskeladdenDialogue (AskeladdenDialogue.kt) does, recorded by
oracle/askeladden-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, attrs, male, the inventory, `room`) plus the
quest kit's `questDefinitions` (The Fremennik Trials, base-only by its constructor values) and `questStages`.
Actions: `register` (the dialogue), `openId` (Talk-to), `handle` (Continue).
"""

CLASS = 'content.region.fremennik.rellekka.quest.thefremenniktrials.AskeladdenDialogue'
# FremennikTrials by its constructor values, a base-only quest (docs/fremennik-trials.md).
DEFINITION = ['THE_FREMENNIK_TRIALS', 64, 63, 3, 347, 0, 1, 10]
NPC = 2439
INDEX = 64
NOTE, ROCK, COINS = 3709, 3695, 995

NEEDED_EVENTS = ['gameSetAttribute', 'setAttribute', 'add', 'remove', 'freeSlots']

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
    # Coins stack; the note and the rock take a slot each (the kit has no item definitions).
    out.setdefault('stackable', [COINS])
    out.setdefault('unstackable', [NOTE, ROCK])
    return out, sweep


def cases():
    start = [REGISTER, TALK]
    yield case('nothing', start + C(1), 1, stage=0)
    yield case('nothing: the end', start + C(10), None, stage=0)
    yield case('lalli talked to, not started', start + C(1), 1, stage=0, attrs={'fremtrials:lalli-talkedto': True})
    yield case('lalli talked to, mistyped', start, 1, stage=0, attrs={'fremtrials:lalli-talkedto': 1})
    yield case('unregistered quest', start, 1, registered=False)
    rock = start + C(13)
    yield case('started: the wool', start + C(5), None)
    yield case('started: the pet rock', rock, len(rock) - 1)
    yield case('started: the pet rock: the end', rock + C(1), None)
    yield case('started: the pet rock, no room', rock, None, room=0)
    deal = start + C(6)
    tax = {'sigmund-steps': 13}
    yield case('the promise: the price', deal, None, attrs=tax)
    yield case('the promise: yes', deal + [H(2)], len(deal), attrs=tax, inventory={str(COINS): 5000})
    yield case('the promise: bought', deal + [H(2), H(1)], len(deal) + 1, attrs=tax, inventory={str(COINS): 6000})
    yield case('the promise: bought: the end', deal + [H(2), H(1), H(1)], None, attrs=tax, inventory={str(COINS): 5000})
    yield case('the promise: too few coins', deal + [H(2), H(2), H(1), H(1)], None, attrs=tax, inventory={str(COINS): 4999})
    yield case('the promise: full', deal + [H(2), H(2)], None, attrs=tax, inventory={str(COINS): 5000}, freeSlots=0)
    yield case('the promise: no', deal + [H(3), H(3), H(1), H(1)], None, attrs=tax)
    yield case('the promise: a third button', deal + [H(4), H(1)], None, attrs=tax)
    yield case('the note held', start + C(8), 1, inventory={str(NOTE): 1}, attrs=tax)
    yield case('sigmund returning', start + C(2), 1, attrs={'sigmundreturning': True})
    done = {'fremennikname': 'Tonkar'}
    talk = start + C(4)
    yield case('complete: the name', talk, 3, stage=100, attrs=done)
    yield case('complete, no name', talk, None, stage=100)
    yield case('complete: things to do', talk + [H(2)] + C(3), None, stage=100, attrs=done)
    yield case('complete: a new rock', talk + [H(3)] + C(2), len(talk) + 1, stage=100, attrs=done)
    yield case('complete: a third button', talk + [H(4), H(1)], None, stage=100, attrs=done)
