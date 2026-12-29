"""Cases for fortress-guard-dialogue: what the original FortressGuardDialogue does (with BKListenDialogue, BKFortressPlugin and
BKCabbagePlugin registered), recorded by oracle/fortress-guard-dialogue/generate.py.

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

NEEDED_EVENTS = ['getObject', 'localNpcs', 'handleAutowalkDoor', 'sendChat', 'combatAttack']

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
    # FortressGuardDialogue: talk-to out of and in uniform.
    talk = SETUP + [{'op': 'openId', 'key': 4605, 'npc': 0}]
    yield from walk('guard: no uniform, please', talk, C(5) + [O(1)] + C(2))
    yield from walk('guard: no uniform, the uniform', talk, C(5) + [O(2)] + C(5))
    yield case('guard: no uniform, button 9', talk + C(5) + [H(9)], N + 6)
    yield case('guard: the helm alone', talk, N, equipment={str(HELM): 1})
    yield from walk('guard: in uniform', talk, C(2), equipment=UNIFORM)
    # The two-argument opening (the guards' door) and the three-argument one (the meeting room).
    two = SETUP + [{'op': 'openArgs', 'key': 4605, 'args': [{'npc': 1}, True]}]
    yield from walk('guard: door, work here', two, C(1) + [O(1)] + C(5))
    yield from walk('guard: door, sorry', two, C(1) + [O(2)] + C(2))
    yield from walk('guard: door, belong', two, C(1) + [O(3)] + C(3))
    three = SETUP + [{'op': 'openArgs', 'key': 4605, 'args': [{'npc': 0}, True, True]}]
    yield from walk("guard: meeting, won't", three, C(1) + [O(1)] + C(2))
    yield from walk('guard: meeting, anyway', three, C(1) + [O(2)] + C(1), objects=[MEETING_DOOR], at=[3019, 3515, 0])
    yield case('guard: meeting, anyway, no knight', three + C(1) + [O(2)] + C(1), N + 3, objects=[MEETING_DOOR],
               at=[3019, 3515, 0], npcs=[4605, 4604])
    yield case('guard: meeting, button 5', three + C(1) + [H(5)], N + 2)
    yield case('guard: null npc', SETUP + [{'op': 'openArgs', 'key': 4605, 'args': [None]}], N)
