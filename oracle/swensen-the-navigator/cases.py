"""Cases for swensen-the-navigator: what the original SwensenTheNavigator (SwensenTheNavigator.kt) does, recorded by
oracle/swensen-the-navigator/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, attrs, male, the inventory, `room`) plus the
quest kit's `questDefinitions` (The Fremennik Trials, base-only by its constructor values) and `questStages`.
Actions: `register` (the dialogue), `openId` (Talk-to), `handle` (Continue; an options button is 2, 3, ...).
"""

CLASS = 'content.region.fremennik.rellekka.quest.thefremenniktrials.SwensenTheNavigator'
# FremennikTrials by its constructor values, a base-only quest (docs/fremennik-trials.md).
DEFINITION = ['THE_FREMENNIK_TRIALS', 64, 63, 3, 347, 0, 1, 10]
NPC = 1283
INDEX = 64
FORECAST, MAP = 3705, 3704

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
    out.setdefault('unstackable', [FORECAST, MAP])
    return out, sweep


def cases():
    start = [REGISTER, TALK]
    yield case('not started', start, 1, stage=0)
    yield case('not started: the end', start + C(3), None, stage=0)
    yield case('unregistered quest', start, 1, registered=False)
    yield case('a null NPC', [REGISTER, {'op': 'openId', 'key': NPC}], 1)
    yield case('the prototype: a null player', [REGISTER], None)
    menu = start + C(11)
    yield case('the trial: the first lines', start + C(4), None)
    yield case('the trial: the choice', menu, None)
    yield case('the trial: no', menu + [H(3)] + C(1), None)
    yield case('the trial: a third button', menu + [H(4), H(1)], None)
    yes = menu + [H(2)]
    yield case('the trial: yes: accepted', yes + C(2), len(yes) + 1)
    yield case('the trial: yes: the end', yes + C(3), None)
    maze = {'fremtrials:maze-complete': True, 'fremtrials:swensen-accepted': True}
    yield case('the maze complete', start + C(3), 3, attrs=dict(maze, **{'fremtrials:votes': 4}))
    yield case('the maze complete: the end', start + C(4), None, attrs=maze)
    yield case('the maze complete, votes mistyped', start + C(3), None, attrs=dict(maze, **{'fremtrials:votes': 'v'}))
    yield case('maze-complete mistyped', start + C(1), None, attrs={'fremtrials:maze-complete': 1})
    yield case('the maze complete before the quest', start + C(3), None, stage=0, attrs=maze)
    yield case('the vote given', start + C(1), None, attrs={'fremtrials:swensen-vote': True})
    done = {'fremennikname': 'Jikkal'}
    yield case('complete', start + C(3), 1, stage=100, attrs=done)
    yield case('complete: the end', start + C(4), None, stage=100, attrs=done)
    yield case('complete, a woman, no name', start + C(1), None, stage=100, male=False)
    yield case('complete: name mistyped', start, 1, stage=100, attrs={'fremennikname': 7})
    yield case('steps 8: the chain', start + C(9), 9, attrs={'sigmund-steps': 8})
    yield case('steps 8: the end', start + C(10), None, attrs={'sigmund-steps': 8})
    yield case('steps 9', start + C(3), None, attrs={'sigmund-steps': 9})
    yield case('steps mistyped', start, 1, attrs={'sigmund-steps': True})
    yield case('returning', start + C(2), None, attrs={'sigmundreturning': True})
    yield case('the forecast', start + C(4), 4, inventory={str(FORECAST): 1})
    yield case('the forecast: the end', start + C(6), None, inventory={str(FORECAST): 1})
    yield case('the forecast, no room', start + C(6), None, inventory={str(FORECAST): 1}, room=0)
    yield case('the map', start + C(3), None, inventory={str(MAP): 1})
