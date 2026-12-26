"""Cases for olaf-the-bard: what the original OlafTheBard (OlafTheBard.kt) does, recorded by
oracle/olaf-the-bard/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, attrs, male, the inventory, `room`) plus the
quest kit's `questDefinitions` (The Fremennik Trials, base-only by its constructor values) and `questStages`.
Actions: `register` (the dialogue), `openId` (Talk-to), `handle` (Continue; an options button is 2, 3, ...).
"""

CLASS = 'content.region.fremennik.rellekka.quest.thefremenniktrials.OlafTheBard'
# FremennikTrials by its constructor values, a base-only quest (docs/fremennik-trials.md).
DEFINITION = ['THE_FREMENNIK_TRIALS', 64, 63, 3, 347, 0, 1, 10]
NPC = 1269
INDEX = 64
BOOTS, BALLAD = 3700, 3699

NEEDED_EVENTS = ['setAttribute', 'ContentAPI.setAttribute', 'ContentAPI.removeItem', 'ContentAPI.addItem']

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
    out.setdefault('unstackable', [BOOTS, BALLAD])
    return out, sweep


def cases():
    start = [REGISTER, TALK]
    yield case('not started', start, 1, stage=0)
    yield case('not started: the end', start + C(1), None, stage=0)
    yield case('unregistered quest', start, 1, registered=False)
    yield case('a null NPC', [REGISTER, {'op': 'openId', 'key': NPC}], 1)
    menu = start + C(8)
    yield case('the trial: the first lines', start + C(3), None)
    yield case('the trial: the choice', menu, None)
    yield case('the trial: no', menu + [H(3)] + C(1), None)
    yield case('the trial: a third button', menu + [H(4), H(1)], None)
    yes = menu + [H(2)]
    yield case('the trial: yes: accepted', yes + C(1), len(yes))
    yield case('the trial: yes: the instructions', yes + C(12), None)
    yield case('the trial: yes: the end', yes + C(21), None)
    yield case('accepted', start + C(1), 1, attrs={'fremtrials:olaf-accepted': True})
    yield case('accepted mistyped', start, 1, attrs={'fremtrials:olaf-accepted': 'x'})
    played = {'lyreConcertPlayed': True, 'fremtrials:olaf-accepted': True}
    yield case('the concert played', start + C(2), None, attrs=played)
    yield case('the concert played: the vote', start + C(3), 3, attrs=dict(played, **{'fremtrials:votes': 2}))
    yield case('the concert played: the end', start + C(4), None, attrs=played)
    yield case('the concert played, votes mistyped', start + C(3), None, attrs=dict(played, **{'fremtrials:votes': True}))
    yield case('lyreConcertPlayed mistyped', start, 1, attrs={'lyreConcertPlayed': 4})
    yield case('the concert played before the quest', start + C(3), None, stage=0, attrs=played)
    done = {'fremennikname': 'Jikkal'}
    yield case('complete: the menu', start + C(1), 1, stage=100, attrs=done)
    yield case('complete: the lyre', start + C(1) + [H(2)] + C(6), None, stage=100, attrs=done)
    yield case('complete: forget', start + C(1) + [H(3)] + C(1), None, stage=100)
    yield case('complete: name mistyped', start + C(1), None, stage=100, attrs={'fremennikname': 7})
    yield case('steps 2: the chain', start + C(8), 8, attrs={'sigmund-steps': 2})
    yield case('steps 2: the end', start + C(9), None, attrs={'sigmund-steps': 2})
    yield case('steps 3', start + C(2), None, attrs={'sigmund-steps': 3})
    yield case('steps mistyped', start, 1, attrs={'sigmund-steps': 'two'})
    yield case('returning', start + C(2), None, attrs={'sigmundreturning': True})
    yield case('the boots', start + C(1), 1, inventory={str(BOOTS): 1})
    yield case('the boots: the ballad', start + C(2), 2, inventory={str(BOOTS): 1})
    yield case('the boots: the end', start + C(4), None, inventory={str(BOOTS): 1})
    yield case('the boots, no room', start + C(4), None, inventory={str(BOOTS): 1}, room=0)
    yield case('the ballad', start + C(4), None, inventory={str(BALLAD): 1})
    yield case('the ballad and the boots', start + C(1), None, inventory={str(BALLAD): 1, str(BOOTS): 1})
