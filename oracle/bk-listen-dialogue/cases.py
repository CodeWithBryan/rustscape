"""Cases for bk-listen-dialogue: what the original BKListenDialogue, FortressGuardDialogue, BKFortressPlugin and
BKCabbagePlugin do, recorded by oracle/bk-listen-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, inventory, equipment, `at`: the player's
location, `objects`: RegionManager's scenery) plus the quest kit's `questClasses` (BlackKnightsFortress) and
`questStages`. Actions: `register` (a dialogue), `registerOption` (a handler's newInstance), `openId`, `openArgs`,
`sceneryOption`, `itemOption`, `useWith`, `handle` (Continue; an option is its button) and `pulse` (a kept pulse run
once). `sweep` is the index of an action whose recorded calls each fail once in turn, or None.
"""

LISTEN = 'content.region.asgarnia.falador.quest.blackknightsfortress.BKListenDialogue'
GUARD = 'content.region.asgarnia.falador.quest.blackknightsfortress.FortressGuardDialogue'
FORTRESS = 'content.region.asgarnia.falador.quest.blackknightsfortress.BKFortressPlugin'
CABBAGE = 'content.region.asgarnia.falador.quest.blackknightsfortress.BKCabbagePlugin'
QUEST = 'content.region.asgarnia.falador.quest.blackknightsfortress.BlackKnightsFortress'
INDEX = 14
KEY = 992752973
DOSSIER, HELM, CHAIN, CAB, MANOR_CAB = 9589, 1139, 1101, 1965, 1967
UNIFORM = {str(HELM): 1, str(CHAIN): 1}
WORN = {'0': [HELM, 1], '4': [CHAIN, 1]}

NEEDED_EVENTS = ['climb', 'climbLadder', 'submitPulse', 'handleAutowalkDoor', 'lockForever', 'unlock', 'addHandler', 'findNpc', 'ContentAPI.inEquipment']

SETUP = [{'op': 'register', 'class': LISTEN}, {'op': 'register', 'class': GUARD},
         {'op': 'registerOption', 'class': FORTRESS}, {'op': 'registerOption', 'class': CABBAGE}]
N = len(SETUP)
MEETING_DOOR = [2338, 3020, 3515, 0]


def H(b=1):
    return {'op': 'handle', 'b': b}


def O(n):
    return H(n + 1)


def C(n):
    return [H(1)] * n


def S(id, option, at):
    return {'op': 'sceneryOption', 'id': id, 'option': option, 'at': list(at)}


def P(i=0):
    return {'op': 'pulse', 'i': i}


def case(name, actions, sweep=None, stage=0, registered=True, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', [4605, 4604, 179])
    out.setdefault('unstackable', [DOSSIER, HELM, CHAIN, CAB, MANOR_CAB])
    out.setdefault('stackable', [995])
    out.setdefault('equipSlots', {str(HELM): 0, str(CHAIN): 4})
    out.setdefault('worn', {})
    out['questClasses'] = [QUEST] if registered else []
    out['questStages'] = {str(INDEX): stage}
    return out, sweep


def walk(name, prefix, steps, **kw):
    for n in range(len(steps) + 1):
        actions = prefix + steps[:n]
        yield case(f'{name} {n}', actions, len(actions) - 1, **kw)
    yield case(f'{name}: past the end', prefix + steps + [H()], None, **kw)


def cases():
    yield case('registration', SETUP, 0)
    for i in range(1, N):
        yield case(f'registration {i}', SETUP, i)
    # BKListenDialogue on its own: the meeting and the cabbage.
    yield from walk('listen: the meeting', SETUP + [{'op': 'openId', 'key': KEY}], C(9), stage=10)
    cab = SETUP + [{'op': 'openArgs', 'key': KEY, 'args': [True, True]}]
    yield from walk('listen: the cabbage', cab, C(7), stage=20, inventory={str(CAB): 1})
    yield case('listen: the cabbage gone', cab + C(6), N + 6, stage=20)
    yield case('listen: the cabbage gone, Continue', cab + C(7), None, stage=20)
    yield case('listen: unregistered quest', SETUP + [{'op': 'openId', 'key': KEY}] + C(9), N + 9, registered=False)
    # BKFortressPlugin's scenery.
    for at, sweep in (([3008, 3515, 0], N), ([3009, 3515, 0], N), ([3007, 3515, 0], None)):
        for door in (73, 74):
            yield case(f'large door {door} from {at[0]}', SETUP + [S(door, 'open', (3008, 3515, 0))], sweep, at=at)
    for at, kw, sweep in (([3016, 3514, 0], {}, N), ([3016, 3514, 0], {'equipment': UNIFORM, 'worn': WORN}, N),
                          ([3016, 3514, 0], {'equipment': {str(CHAIN): 1}, 'worn': {'4': [CHAIN, 1]}}, None), ([3016, 3515, 0], {}, N),
                          ([3016, 3516, 0], {}, N)):
        yield case(f'guards door from {at[:2]} {sorted(kw.get("equipment", {}))}',
                   SETUP + [S(2337, 'open', (3016, 3515, 0))], sweep, at=at, **kw)
    yield from walk('guards door: the guard', SETUP + [S(2337, 'open', (3016, 3515, 0))], C(1), at=[3016, 3514, 0])
    for at, sweep in (([3020, 3515, 0], N), ([3019, 3515, 0], N)):
        yield case(f'meeting door from {at[0]}', SETUP + [S(2338, 'open', (3020, 3515, 0))], sweep, at=at)
    yield from walk('meeting door: the guard', SETUP + [S(2338, 'open', (3020, 3515, 0))], C(1), at=[3019, 3515, 0])
    yield case('meeting door: no guard', SETUP + [S(2338, 'open', (3020, 3515, 0))], N, at=[3019, 3515, 0],
               npcs=[4604, 179])
    yield case('secret wall', SETUP + [S(2341, 'push', (3016, 3517, 0))], N)
    ladders = [(17160, 'climb-down', (3022, 3518, 1)), (17160, 'climb-down', (3022, 3519, 1))]
    ladders += [(17149, 'climb-down', at) for at in ((3023, 3513, 2), (3025, 3513, 2), (3016, 3519, 2),
                                                      (3015, 3519, 1), (3017, 3516, 2), (3000, 3000, 0))]
    ladders += [(17148, 'climb-up', at) for at in ((3021, 3510, 0), (3015, 3519, 0), (3016, 3519, 0), (3017, 3519, 0))]
    for id, option, at in ladders:
        yield case(f'ladder {id} at {at}', SETUP + [S(id, option, at)], N)
    grill = SETUP + [S(2342, 'listen-at', (3021, 3510, 1)), P()]
    yield case('grill', grill[:-1], N)
    yield case('grill: the pulse', grill, N + 1, stage=10)
    yield from walk('grill: the meeting', grill, C(9), stage=10)
    # The dossier.
    read = SETUP + [{'op': 'itemOption', 'id': DOSSIER, 'option': 'read'}]
    yield case('dossier: not held', read, N)
    pulses = read + [P()] * 8
    for n in range(9):
        yield case(f'dossier: read {n}', pulses[:N + 1 + n], N + n, inventory={str(DOSSIER): 1})
    yield case('dossier: other option', SETUP + [{'op': 'itemOption', 'id': DOSSIER, 'option': 'drop'}], None,
               inventory={str(DOSSIER): 1})
    # BKCabbagePlugin.
    for item in (CAB, MANOR_CAB):
        for stage in (20, 10, 30):
            use = SETUP + [{'op': 'useWith', 'item': item, 'with': 2336, 'at': [3031, 3507, 1]}]
            yield case(f'cabbage {item} at stage {stage}', use, N, stage=stage, inventory={str(item): 1})
    use = SETUP + [{'op': 'useWith', 'item': CAB, 'with': 2336, 'at': [3031, 3507, 1]}]
    yield from walk('cabbage: the potion', use, C(7), stage=20, inventory={str(CAB): 1})
    yield case('cabbage: other item', SETUP + [{'op': 'useWith', 'item': 1942, 'with': 2336, 'at': [3031, 3507, 1]}],
               None, stage=20)
    yield case('cabbage: unregistered quest', use, N, registered=False)
