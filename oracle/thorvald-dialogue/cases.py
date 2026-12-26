"""Cases for thorvald-dialogue: what the original ThorvaldDialogue (ThorvaldDialogue.kt) does, recorded by
oracle/thorvald-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, attrs, male, the inventory, `room`) plus the
quest kit's `questDefinitions` (The Fremennik Trials, base-only by its constructor values) and `questStages`.
Actions: `register` (the dialogue), `openId` (Talk-to), `handle` (Continue; an options button is 2, 3, ...).
"""

CLASS = 'content.region.fremennik.rellekka.quest.thefremenniktrials.ThorvaldDialogue'
# FremennikTrials by its constructor values, a base-only quest (docs/fremennik-trials.md).
DEFINITION = ['THE_FREMENNIK_TRIALS', 64, 63, 3, 347, 0, 1, 10]
NPC = 1289
INDEX = 64
TOKEN, CONTRACT = 3706, 3710

NEEDED_EVENTS = ['setAttribute', 'ContentAPI.removeItem', 'ContentAPI.addItem']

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
    out.setdefault('unstackable', [TOKEN, CONTRACT])
    return out, sweep


def cases():
    start = [REGISTER, TALK]
    yield case('not started', start, 1, stage=0)
    yield case('not started: the end', start + C(1), None, stage=0)
    yield case('a negative stage', start + C(1), 1, stage=-1)
    yield case('unregistered quest', start, 1, registered=False)
    yield case('a null NPC', [REGISTER, {'op': 'openId', 'key': NPC}], 1)
    menu = start + C(14)
    yield case('the trial: the first lines', start + C(5), None)
    yield case('the trial: the choice', menu, None)
    yield case('the trial: no', menu + [H(3)] + C(2), None)
    yield case('the trial: a third button', menu + [H(4), H(1)], None)
    yes = menu + [H(2)]
    yield case('the trial: yes', yes, len(yes) - 1)
    yield case('the trial: yes: the end', yes + C(9), None)
    acc = {'fremtrials:warrior-accepted': True}
    yield case('accepted: the questions', start, 1, attrs=acc)
    yield case('accepted: again', start + [H(2)] + C(2), None, attrs=acc)
    yield case('accepted: the opponent', start + [H(3)] + C(18), None, attrs=acc)
    yield case('accepted: something else', start + [H(4)] + C(8), None, attrs=acc)
    yield case('accepted: a fourth button', start + [H(5), H(1)], None, attrs=acc)
    yield case('accepted mistyped', start, 1, attrs={'fremtrials:warrior-accepted': 3})
    yield case('the vote given', start + C(2), 1, attrs={'fremtrials:thorvald-vote': True})
    yield case('the vote given before the quest', start + C(1), None, stage=0, attrs={'fremtrials:thorvald-vote': True})
    yield case('the vote mistyped', start, 1, attrs={'fremtrials:thorvald-vote': 'y'})
    fought = [REGISTER, dict(op='openArgs', key=NPC, args=[{'npc': 0}, 1])]
    yield case('after the fight', fought + C(6), 1)
    yield case('after the fight, complete', fought + C(1), None, stage=100)
    yield case('one argument', [REGISTER, dict(op='openArgs', key=NPC, args=[{'npc': 0}])] + C(1), None)
    yield case('complete', start + C(2), 1, stage=100)
    yield case('steps 10: the chain', start + C(11), 11, attrs={'sigmund-steps': 10})
    yield case('steps 10: the end', start + C(12), None, attrs={'sigmund-steps': 10})
    yield case('steps 11', start + C(2), None, attrs={'sigmund-steps': 11})
    yield case('steps mistyped', start, 1, attrs={'sigmund-steps': False})
    yield case('returning', start + C(2), None, attrs={'sigmundreturning': True})
    yield case('the token', start + C(4), 4, inventory={str(TOKEN): 1})
    yield case('the token: the end', start + C(6), None, inventory={str(TOKEN): 1})
    yield case('the contract', start + C(3), None, inventory={str(CONTRACT): 1})
