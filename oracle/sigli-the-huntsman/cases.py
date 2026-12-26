"""Cases for sigli-the-huntsman: what the original SigliTheHuntsman (SigliTheHuntsman.kt) does, recorded by
oracle/sigli-the-huntsman/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, attrs, male, the inventory, `room`) plus the
quest kit's `questDefinitions` (The Fremennik Trials, base-only by its constructor values) and `questStages`.
Actions: `register` (the dialogue), `openId` (Talk-to), `handle` (Continue; an options button is 2, 3, ...).
"""

CLASS = 'content.region.fremennik.rellekka.quest.thefremenniktrials.SigliTheHuntsman'
# FremennikTrials by its constructor values, a base-only quest (docs/fremennik-trials.md).
DEFINITION = ['THE_FREMENNIK_TRIALS', 64, 63, 3, 347, 0, 1, 10]
NPC = 1281
INDEX = 64
BOWSTRING, MAP, TALISMAN, CHARGED = 3702, 3701, 3696, 3697

NEEDED_EVENTS = ['setAttribute', 'removeAttribute', 'ContentAPI.removeItem', 'ContentAPI.addItem']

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
    out.setdefault('unstackable', [TALISMAN, CHARGED, MAP, BOWSTRING])
    return out, sweep


def cases():
    start = [REGISTER, TALK]
    yield case('not started', start, 1, stage=0)
    yield case('not started: the end', start + C(1), None, stage=0)
    yield case('unregistered quest', start, 1, registered=False)
    yield case('a null NPC', [REGISTER, {'op': 'openId', 'key': NPC}], 1)
    menu = start + C(11)
    yield case('the trial: the first lines', start + C(4), None)
    yield case('the trial: the choice', menu, None)
    yield case('the trial: forget it', menu + [H(3)] + C(1), None)
    yield case('the trial: what is a draugen', menu + [H(2)] + C(5), None)
    accept = menu + [H(2)] + C(6)
    yield case('the trial: accept or not', accept, None)
    yield case('the trial: no', accept + [H(3)] + C(1), None)
    yes = accept + [H(2)]
    yield case('the trial: yes: the talisman', yes + C(3), len(yes) + 2)
    yield case('the trial: yes: accepted', yes + C(5), len(yes) + 4)
    yield case('the trial: yes: the end', yes + C(6), None)
    yield case('the trial: yes, no room', yes + C(6), None, room=0)
    yield case('the trial: a third button', menu + [H(4), H(1)], None)
    yield case('the vote given', start + C(1), 1, attrs={'fremtrials:sigli-vote': True})
    yield case('the vote mistyped', start, 1, attrs={'fremtrials:sigli-vote': 2})
    yield case('the vote given before the quest', start + C(1), None, stage=0, attrs={'fremtrials:sigli-vote': True})
    killed = {'fremtrials:draugen-killed': True}
    yield case('the draugen killed', start, 1, attrs=killed)
    yield case('the draugen killed: the talisman', start + C(1), 2, attrs=dict(killed, **{'fremtrials:votes': 3}),
               inventory={str(CHARGED): 1})
    yield case('the draugen killed: the end', start + C(2), None, attrs=killed, inventory={str(CHARGED): 1})
    yield case('the draugen killed, no talisman', start + C(2), None, attrs=killed)
    yield case('the draugen killed, votes mistyped', start + C(1), None,
               attrs=dict(killed, **{'fremtrials:votes': 'x'}), inventory={str(CHARGED): 1})
    yield case('draugen-killed mistyped', start, 1, attrs={'fremtrials:draugen-killed': 1})
    done = {'fremennikname': 'Jikkal'}
    yield case('complete', start + C(3), 2, stage=100, attrs=done)
    yield case('complete: no name', start + C(4), None, stage=100)
    yield case('complete: name mistyped', start + C(1), None, stage=100, attrs={'fremennikname': 5})
    yield case('steps 5: the chain', start + C(9), 9, attrs={'sigmund-steps': 5})
    yield case('steps 5: the end', start + C(10), None, attrs={'sigmund-steps': 5})
    yield case('steps 6', start + C(3), None, attrs={'sigmund-steps': 6})
    yield case('steps mistyped', start + C(1), None, attrs={'sigmund-steps': True})
    yield case('returning', start + C(2), None, attrs={'sigmundreturning': True})
    yield case('returning mistyped', start + C(1), None, attrs={'sigmundreturning': 1})
    yield case('the bowstring', start + C(1), 1, inventory={str(BOWSTRING): 1})
    yield case('the bowstring: the map', start + C(3), None, inventory={str(BOWSTRING): 1})
    yield case('the bowstring, no room', start + C(3), None, inventory={str(BOWSTRING): 1}, room=0)
    yield case('the map', start + C(3), None, inventory={str(MAP): 1})
    yield case('the map and the bowstring', start + C(1), None, inventory={str(MAP): 1, str(BOWSTRING): 1})
