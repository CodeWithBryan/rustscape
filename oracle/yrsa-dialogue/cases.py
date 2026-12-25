"""Cases for yrsa-dialogue: what the original YrsaDialogue (YrsaDialogue.kt) does, recorded by
oracle/yrsa-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, attrs, male, the inventory, `room`) plus the
quest kit's `questDefinitions` (The Fremennik Trials, base-only by its constructor values) and `questStages`.
Actions: `register` (the dialogue), `openId` (Talk-to), `handle` (Continue).
"""

CLASS = 'content.region.fremennik.rellekka.quest.thefremenniktrials.YrsaDialogue'
# FremennikTrials by its constructor values, a base-only quest (docs/fremennik-trials.md).
DEFINITION = ['THE_FREMENNIK_TRIALS', 64, 63, 3, 347, 0, 1, 10]
NPC = 1301
INDEX = 64
STATEMENT, BOOTS = 3708, 3700

NEEDED_EVENTS = ['gameSetAttribute', 'ContentAPI.removeItem', 'ContentAPI.addItem', 'openShop']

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
    yield case('complete: the shop', start + C(1), 1, stage=100)
    yield case('complete: buy', start + C(1) + [H(2)], 2, stage=100)
    yield case('complete: buy: the end', start + C(1) + [H(2), H(1)], None, stage=100)
    yield case('complete: nothing', start + C(1) + [H(3), H(1)], None, stage=100)
    yield case('complete: nothing: the end', start + C(1) + [H(3), H(1), H(1)], None, stage=100)
    yield case('complete: a third button', start + C(1) + [H(4), H(1)], None, stage=100)
    yield case('unregistered quest', start, 1, registered=False)
    yield case('a null NPC', [REGISTER, {'op': 'openId', 'key': NPC}], 1)
    boots = {'sigmund-steps': 3}
    yield case('steps 3: the boots', start, 1, attrs=boots)
    deal = start + C(6)
    yield case('steps 3: the deal', deal, len(deal) - 1, attrs=boots)
    yield case('steps 3: the end', deal + C(1), None, attrs=boots)
    yield case('steps 4: the tax', start + C(2), 1, attrs={'sigmund-steps': 4})
    yield case('sigmund returning', start + C(2), 1, attrs={'sigmundreturning': True, 'sigmund-steps': 4})
    yield case('the boots held', start + C(2), 1, inventory={str(BOOTS): 1}, attrs={'sigmundreturning': True})
    yield case('the statement', start + C(1), 1, inventory={str(STATEMENT): 1}, room=1)
    yield case('the statement: the end', start + C(3), None, inventory={str(STATEMENT): 1}, room=1)
    yield case('the statement: no room', start + C(2), None, inventory={str(STATEMENT): 1}, room=0)
    yield case('the statement and the boots', start + C(2), None, inventory={str(STATEMENT): 1, str(BOOTS): 1}, room=1)
