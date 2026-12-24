"""Cases for cave-monk: what the original CaveMonk does, recorded by oracle/cave-monk/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, the Prayer level in `skills`, the quest kit's
`prayerPoints`) plus the quest kit's `questDefinitions` (Lost City by its constructor values) and `questStages`.
Actions: `register` (the dialogue), `openId` (Talk-to), `handle` (Continue; an option is its button).
"""

CLASS = 'content.region.misc.entrana.dialogue.CaveMonk'
LOST_CITY = ['LOST_CITY', 83, 82, 3, 147, 0, 1, 6]
INDEX = 83
NPC = 656
PRAYER = 5

NEEDED_EVENTS = ['skillLevel', 'prayerPoints', 'decrementPrayerPoints', 'teleportLocation']

REGISTER = {'op': 'register', 'class': CLASS}
TALK = {'op': 'openId', 'key': NPC, 'npc': 0}
START = [REGISTER, TALK]


def H(b):
    return {'op': 'handle', 'b': b}


def O(n):
    """Option n: its button n + 1 (the first line is the title)."""
    return H(n + 1)


def C(n):
    return [H(1)] * n


def case(name, actions, sweep=None, stage=20, registered=True, prayer=43, points=43.0, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', [NPC])
    out['questDefinitions'] = [LOST_CITY] if registered else []
    out['questStages'] = {str(INDEX): stage}
    out['skills'] = {str(PRAYER): prayer}
    out['prayerPoints'] = points
    return out, sweep


def cases():
    last = lambda actions: len(actions) - 1
    for stage in (0, 10):
        yield case(f'stage {stage}', START, 1, stage=stage)
        path = START + C(2)
        yield case(f'stage {stage}: none of your business', path, last(path), stage=stage)
        yield case(f'stage {stage}: past the end', path + C(1), None, stage=stage)
    for stage in (5, 20, 21, 100):
        yield case(f'stage {stage}: the warning', START, 1, stage=stage)
    options = START + C(3)
    yield case('the options', options, last(options))
    back = options + [O(1), H(1)]
    yield case('turning back', back, last(back))
    risk = options + [O(2), H(1)]
    yield case('the risk', risk, last(risk))
    yield case('the risk, past the end', risk + C(1), None)
    for prayer, points in [(3, 3.0), (2, 43.0), (43, 2.0), (43, 2.5), (1, 1.0), (99, 0.0), (99, 99.0), (3, 2.0)]:
        yield case(f'the risk at Prayer {prayer}, {points} points', risk, last(risk), prayer=prayer, points=points)
    yield case('the risk at stage 100', risk, None, stage=100)
    yield case('options: no button', options + [H(4), H(1)], None)
    yield case('the quest unregistered', START, 1, registered=False)
