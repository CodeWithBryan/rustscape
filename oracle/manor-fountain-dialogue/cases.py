"""Cases for manor-fountain-dialogue: what the original ManorFountainDialogue, DraynorManorPlugin,
ErnestTheChickenPlugin (with LeverZone) and FishfoodPlugin do, recorded by oracle/manor-fountain-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (inventory, attrs, `at`: the player's location,
`objects`: RegionManager's scenery, `secondDoor`, `draynorLevers`: the saved levers) plus the quest kit's
`questClasses` (ErnestTheChicken). Actions: `register` (the fountain's dialogue), `registerOption` (a handler's
newInstance), `sceneryOption`, `useItem` (an item on an item), `zone` (LeverZone's enter or leave), `handle`
(Continue) and `pulse` (a kept pulse run once). `sweep` is the index of an action whose recorded calls each fail
once in turn, or None.
"""

FOUNTAIN = 'content.region.misthalin.draynor.handlers.ManorFountainDialogue'
MANOR = 'content.region.misthalin.draynor.handlers.DraynorManorPlugin'
LEVERS = 'content.region.misthalin.draynor.quest.ernest.ErnestTheChickenPlugin'
FISHFOOD = 'content.global.handlers.item.withitem.FishfoodPlugin'
QUEST = 'content.region.misthalin.draynor.quest.ernest.ErnestTheChicken'
GAUGE, KEY, SPADE = 271, 275, 952
FISH_FOOD, POISON, POISONED = 272, 273, 274
ITEMS = [GAUGE, KEY, SPADE, FISH_FOOD, POISON, POISONED, 6681, 6675, 6677, 6683, 6679, 6668, 401, 6669]

NEEDED_EVENTS = ['climb', 'agilityWalk', 'getObject', 'sceneryReplaceFor', 'sceneryRemove', 'sceneryAdd', 'pathFind',
                 'pathWalk', 'faceLocation', 'secondDoor', 'submitPulse', 'manualHit', 'getExtension', 'addExtension',
                 'draynorLevers', 'zoneConfigure', 'registerRegion', 'setVarp', 'handleDoor', 'handleAutowalkDoor',
                 'lock', 'groundCreatePlayer', 'pulseRun', 'addHandler', 'sendChat']

SETUP = [{'op': 'register', 'class': FOUNTAIN}, {'op': 'registerOption', 'class': MANOR},
         {'op': 'registerOption', 'class': LEVERS}, {'op': 'registerOption', 'class': FISHFOOD}]
N = len(SETUP)
BOOKCASES = [[155, 3097, 3359, 0], [156, 3097, 3358, 0]]
LEVER_IDS = [11451, 11452, 11453, 11454, 11455, 11456, 11457, 11458, 11459, 11460, 11461, 11462]
DOORS = {  # the door's location -> the tiles beside it
    (3108, 9758): [(3108, 9757), (3108, 9759)],
    (3105, 9760): [(3106, 9760), (3104, 9760)],
    (3105, 9765): [(3104, 9765), (3106, 9765)],
    (3102, 9763): [(3102, 9764), (3102, 9762)],
    (3102, 9758): [(3102, 9759), (3102, 9757)],
    (3100, 9760): [(3101, 9760), (3099, 9760)],
    (3100, 9765): [(3101, 9765), (3099, 9765)],
    (3097, 9763): [(3097, 9762), (3097, 9764)],
    (3100, 9755): [(3101, 9755), (3099, 9755)],
}


def H(b=1):
    return {'op': 'handle', 'b': b}


def C(n):
    return [H(1)] * n


def S(id, option, at):
    return {'op': 'sceneryOption', 'id': id, 'option': option, 'at': list(at)}


def U(item, with_):
    return {'op': 'useItem', 'item': item, 'with': with_}


def P(i=0):
    return {'op': 'pulse', 'i': i}


ENTER = {'op': 'zone', 'do': 'enter'}
LEAVE = {'op': 'zone', 'do': 'leave'}


def case(name, actions, sweep=None, registered=True, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', [])
    out.setdefault('unstackable', ITEMS)
    out.setdefault('stackable', [995])
    out.setdefault('questRandom', [0])
    out['questClasses'] = [QUEST] if registered else []
    out['questStages'] = {}
    return out, sweep


def walk(name, prefix, steps, **kw):
    for n in range(len(steps) + 1):
        actions = prefix + steps[:n]
        yield case(f'{name} {n}', actions, len(actions) - 1, **kw)
    yield case(f'{name}: past the end', prefix + steps + [H()], None, **kw)


def levers(bits):
    return [bool(bits >> i & 1) for i in range(6)]


def cases():
    yield case('registration', SETUP, 0)
    for i in range(1, N):
        yield case(f'registration {i}', SETUP, i)
    fountain = SETUP + [S(153, 'search', (3088, 3335, 0))]
    at = [3088, 3336, 0]
    # The fountain: alive, dead, taken.
    yield from walk('fountain: piranhas', fountain, C(2), at=at)
    yield from walk('fountain: dead fish', fountain, C(2), at=at, attrs={'piranhas-killed': True})
    yield case('fountain: dead fish, full', fountain + C(2), N + 2, at=at, attrs={'piranhas-killed': True},
               freeSlots=0)
    yield from walk('fountain: taken and held', fountain, C(1), at=at,
                    attrs={'piranhas-killed': True, 'pressure-gauge': True}, inventory={str(GAUGE): 1})
    yield from walk('fountain: taken, not held', fountain, C(2), at=at,
                    attrs={'piranhas-killed': True, 'pressure-gauge': True})
    yield case('fountain: gauge held, not taken', fountain + C(1), N + 1, at=at, inventory={str(GAUGE): 1})
    yield case('fountain: unregistered dialogue', SETUP[1:] + [S(153, 'search', (3088, 3335, 0))], N - 1, at=at)
    # The front doors, the locked door, the ladders, the wall.
    for door in (134, 135):
        for y in (3353, 3354, 3360):
            yield case(f'front door {door} from y {y}', SETUP + [S(door, 'open', (3108, 3353, 0))], N,
                       at=[3108, y, 0])
    yield case('locked door, no key', SETUP + [S(131, 'open', (3106, 3368, 0))], N)
    yield case('locked door, key', SETUP + [S(131, 'open', (3106, 3368, 0))], N, inventory={str(KEY): 1})
    yield case('ladder down', SETUP + [S(133, 'climb-down', (3092, 3362, 0))], N)
    yield case('ladder up', SETUP + [S(11498, 'climb-up', (3117, 9754, 0))], N)
    for x in (3084, 3085, 3086, 3090):
        yield case(f'wall from x {x}', SETUP + [S(37703, 'squeeze-through', (3085, 3354, 0))], N,
                   at=[x, 3354, 0])
    # The compost heap.
    heap = SETUP + [S(152, 'search', (3086, 3361, 0))]
    yield from walk('compost: no spade', heap, C(1))
    yield case('compost: the key', heap, N, inventory={str(SPADE): 1})
    yield case('compost: the key, full', heap, N, inventory={str(SPADE): 1}, freeSlots=0)
    yield case('compost: the key held', heap, N, inventory={str(SPADE): 1, str(KEY): 1})
    # The bookcases and the lever.
    for id, at_ in ((155, (3097, 3359, 0)), (156, (3097, 3358, 0)), (160, (3096, 3357, 0))):
        for player in ((3098, 3359), (3098, 3358), (3096, 3359), (3096, 3358)):
            pulses = 10 if id == 160 else 5
            acts = SETUP + [S(id, 'search' if id != 160 else 'pull', at_)] + [P()] * pulses
            for n in range(pulses + 1):
                yield case(f'bookcase {id} from {player}: {n}', acts[:N + 1 + n], N + n,
                           at=[player[0], player[1], 0], objects=BOOKCASES)
        yield case(f'bookcase {id}: gone', SETUP + [S(id, 'search' if id != 160 else 'pull', at_)], N,
                   at=[3098, 3359, 0], objects=BOOKCASES[:1])
        yield case(f'bookcase {id}: none', SETUP + [S(id, 'search' if id != 160 else 'pull', at_)], N,
                   at=[3098, 3359, 0])
    # The levers: pull and inspect each id, from the saved levers.
    base = (3100, 9762, 0)
    for id in LEVER_IDS:
        for saved in (0, 63, 0b101010):
            yield case(f'lever {id}: inspect, saved {saved}', SETUP + [ENTER, S(id, 'inspect', base)], N + 1,
                       at=list(base), draynorLevers=levers(saved))
            pull = SETUP + [ENTER, S(id, 'pull', base), P()]
            yield case(f'lever {id}: pull, saved {saved}', pull[:-1], N + 1, at=list(base),
                       draynorLevers=levers(saved))
            yield case(f'lever {id}: pull and pulse, saved {saved}', pull, N + 2, at=list(base),
                       draynorLevers=levers(saved))
        yield case(f'lever {id}: inspect, no zone', SETUP + [S(id, 'inspect', base)], N, at=list(base))
        yield case(f'lever {id}: pull twice', SETUP + [S(id, 'pull', base), P(), S(id, 'pull', base), P(1)],
                   N + 3, at=list(base))
    yield case('a lever option on the door', SETUP + [S(11450, 'pull', (3108, 9758, 0))], N, at=list(base))
    # Every lever combination: the configs (enter reads, so updateConfigs runs).
    for bits in range(64):
        yield case(f'levers {bits:06b}: enter', SETUP + [ENTER], N, at=list(base), draynorLevers=levers(bits))
        yield case(f'levers {bits:06b}: enter, leave', SETUP + [ENTER, LEAVE], N + 1, at=list(base),
                   draynorLevers=levers(bits))
    for first in (0, 2, 4):
        acts = SETUP + [ENTER, S(LEVER_IDS[first], 'pull', base), P(), LEAVE]
        yield case(f'pull {first}, then leave', acts, N + 3, at=list(base), draynorLevers=levers(63))
    yield case('leave without an extension', SETUP + [LEAVE], N, at=list(base))
    yield case('zone before registration', [ENTER], None)
    # The basement doors' walk.
    for (dx, dy), tiles in DOORS.items():
        for tx, ty in tiles + [(3110, 9770)]:
            acts = SETUP + [S(11450, 'open', (dx, dy, 0)), P()]
            yield case(f'door {dx},{dy} from {tx},{ty}', acts, N + 1, at=[tx, ty, 0])
        tx, ty = tiles[0]
        yield case(f'door {dx},{dy} with a second', SETUP + [S(11450, 'open', (dx, dy, 0)), P()], N + 1,
                   at=[tx, ty, 0], secondDoor=[11450, dx + 1, dy, 0])
    yield case('door: open only', SETUP + [S(11450, 'open', (3108, 9758, 0))], N, at=[3108, 9757, 0])
    # FishfoodPlugin.
    uses = [(POISON, FISH_FOOD), (6681, 6675), (6683, 6675), (6683, 6677), (6681, 6679), (6668, 401)]
    for used, with_ in uses:
        held = {str(used): 1, str(with_): 1}
        yield case(f'use {used} on {with_}', SETUP + [U(used, with_)], N, inventory=held)
        yield case(f'use {used} on {with_}: pulse', SETUP + [U(used, with_), P()], N + 1, inventory=held)
        yield case(f'use {used} on {with_}: pulse, missing', SETUP + [U(used, with_), P()], N + 1,
                   inventory={str(with_): 1})
    yield case('use the wrong pair', SETUP + [U(6681, FISH_FOOD), P()], N + 1,
               inventory={'6681': 1, str(FISH_FOOD): 1})
    yield case('use the wrong pair, missing', SETUP + [U(6681, FISH_FOOD), P()], N + 1)
    yield case('use fish food on poison', SETUP + [U(FISH_FOOD, POISON)], None,
               inventory={str(POISON): 1, str(FISH_FOOD): 1})
    yield case('use something else', SETUP + [U(995, FISH_FOOD)], None)
