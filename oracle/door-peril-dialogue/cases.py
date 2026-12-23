"""Cases for door-peril-dialogue: what the original DoorPerilDialogue and PriestInPerilOptionPlugin do, recorded by
oracle/door-peril-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, attrs, male) plus the quest kit's
`questClasses` (PriestInPeril, registered through ClassScanner's QUEST branch) and `questStages`. Actions:
`register` (the dialogue), `registerOption` (the option handler's newInstance(null)), `sceneryOption` (id, at,
option: the handler stored under "option:NAME" in the scenery's definition, then handle(player, scenery, option)),
`option` (npc, option: the NPC's), `openArgs` (the dialogue opened by hand) and `handle` (Continue).
"""

CLASS = 'content.region.misthalin.quest.priestinperil.DoorPerilDialogue'
OPTIONS = 'content.region.misthalin.quest.priestinperil.PriestInPerilOptionPlugin'
QUEST = 'content.region.misthalin.quest.priestinperil.PriestInPeril'
NPC = 54584
DOG = 7711
INDEX = 99  # PriestInPeril's index

NEEDED_EVENTS = ['sceneryHandlerPut', 'npcHandlerPut', 'handleDoor', 'teleportLocation', 'handleImpact',
                 'combatAttack', 'combatStop', 'npcCreate', 'openComponent', 'itemZoom', 'angle']

REGISTER = {'op': 'register', 'class': CLASS}
OPTION = {'op': 'registerOption', 'class': OPTIONS}
START = [REGISTER, OPTION]
STAGES = [0, 10, 11, 12, 13, 14, 15, 16, 17, 18, 100]
# Where each scenery stands (the temple's), and its registered options.
AT = {3444: [3405, 9895, 0], 3445: [3431, 9897, 0], 30707: [3408, 3489, 0], 30708: [3408, 3488, 0],
      30575: [3405, 9907, 0], 30728: [3416, 3485, 0], 3463: [3415, 3489, 2], 3485: [3423, 9890, 0],
      3443: [3423, 3485, 0], 30573: [3405, 3507, 0], 30571: [3405, 9906, 0]}
MONUMENTS = [3493, 3494, 3495, 3496, 3497, 3498, 3499]
MONUMENT_KEYS = {3496: 'hammer', 3498: 'needle', 3495: 'pot', 3497: 'feather', 3494: 'candle', 3499: 'key',
                 3493: 'tinderbox'}
REGISTERED = [(3444, 'open'), (3445, 'open'), (30707, 'open'), (30707, 'knock-at'), (30708, 'open'),
              (30708, 'knock-at'), (30575, 'climb-up'), (30728, 'open'), (3463, 'open'), (3463, 'talk-through'),
              (3485, 'search'), (3443, 'pass-through'), (30573, 'open'), (30571, 'open')]


def H(b):
    return {'op': 'handle', 'b': b}


def C(n):
    """n Continues."""
    return [H(1)] * n


def scenery(id, option, at=None):
    return {'op': 'sceneryOption', 'id': id, 'option': option, 'at': at or AT.get(id, [3415, 3488, 0])}


def dog(option='attack'):
    return {'op': 'option', 'npc': 0, 'option': option}


def case(name, actions, sweep=None, stage=0, registered=True, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', [DOG])
    out['questClasses'] = [QUEST] if registered else []
    out['questStages'] = {str(INDEX): stage}
    return out, sweep


def cases():
    # The registrations: the dialogue, then the option handler's 33 handler puts.
    yield case('register', START, 1)
    # Every registered scenery option at each stage band.
    for id, option in REGISTERED:
        for stage in STAGES:
            sweep = 2 if stage in (0, 13, 100) else None
            yield case(f'{id} {option} at {stage}', START + [scenery(id, option)], sweep, stage=stage)
    # The monuments: study (the screen, the item and the text; the golden or the plain item by its attribute) and
    # take-from (the impact and the message).
    for id in MONUMENTS:
        key = 'priest_in_peril:' + MONUMENT_KEYS[id]
        yield case(f'{id} study', START + [scenery(id, 'study', [3420, 9890, 0])], 2, stage=17)
        yield case(f'{id} study with {key}', START + [scenery(id, 'study', [3420, 9890, 0])], 2, stage=17,
                   attrs={key: True})
        yield case(f'{id} study with {key} false', START + [scenery(id, 'study', [3420, 9890, 0])], None, stage=17,
                   attrs={key: False})
        yield case(f'{id} take-from', START + [scenery(id, 'take-from', [3420, 9890, 0])], 2, stage=17)
    # The dog's attack at each band (the combat pulse's attack and stop).
    for stage in [0, 10, 11, 12, 13, 14, 100]:
        yield case(f'dog at {stage}', START + [dog()], 2, stage=stage)
    yield case('dog talk-to', START + [dog('talk-to')], None, stage=11)
    # Unregistered: an option nobody stored, a scenery nobody registered, and before registration.
    yield case('unregistered option', START + [scenery(3444, 'close')], None, stage=14)
    yield case('unregistered scenery', START + [scenery(1234, 'open')], None, stage=14)
    yield case('before registration', [REGISTER, scenery(3444, 'open'), dog()], None, stage=14)
    # The quest unregistered: getQuest answers null.
    yield case('quest unregistered', START + [scenery(3444, 'open')], 2, registered=False)
    # The knock: DoorPerilDialogue opened with the door.
    knock = START + [scenery(30708, 'knock-at')]
    yield case('knock at 10', knock, 2, stage=10)
    for n in range(1, 12):
        yield case(f'knock at 10, {n} continues', knock + C(n), len(knock) + n - 1 if n in (3, 8, 11) else None,
                   stage=10)
    yield case('knock at 10, then again', knock + C(11) + [scenery(30708, 'knock-at')], None, stage=10)
    yield case('knock at 12', knock, 2, stage=12)
    for n in range(1, 6):
        yield case(f'knock at 12, {n} continues', knock + C(n), len(knock) + n - 1 if n in (2, 4, 5) else None,
                   stage=12)
    yield case('knock at 13', knock, 2, stage=13)
    yield case('knock at 13, the door', knock + C(1), len(knock), stage=13)
    yield case('knock at 13, the door, again', knock + C(2), None, stage=13)
    yield case('knock at 11', knock + C(1), None, stage=11)
    # The dialogue opened by hand: a null door (handleDoor fails), no argument, an NPC (the cast fails).
    yield case('open null door at 13', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': [None]}] + C(1), 2,
               stage=13)
    yield case('open null door at 10', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': [None]}] + C(2), None,
               stage=10)
    yield case('open no args', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': []}], None, stage=10)
    yield case('open npc', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': [{'npc': 0}]}], None, stage=10)
    yield case('open at 0', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': [None]}] + C(1), None, stage=0)
