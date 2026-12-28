"""Cases for witchs-potion-listener: what the original WitchsPotionListener does, recorded by its generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, inventory, ...) plus the quest kit's
`questClasses` (WitchsPotion) and `questStages`, the listener kit's `scenery` ([id, x, y, z] per scenery node) and its
`actions`: `define` (class) and `interact` (type, id, option, node). `sweep` is the index of an action whose recorded
calls each fail once in turn, or None.
"""

CLASS = 'content.region.asgarnia.rimmington.quest.witchpotion.WitchsPotionListener'
QUEST = 'content.region.asgarnia.rimmington.quest.witchpotion.WitchsPotion'
INDEX = 31
CAULDRON = 2024
SCENERY = 1  # IntType.SCENERY.ordinal

NEEDED_EVENTS = ['listen.add', 'itemZoom', 'openComponent']

DEFINE = {'op': 'define', 'class': CLASS}
SCENERIES = [[CAULDRON, 2967, 3205, 0], [2025, 2968, 3206, 0]]


def drink(option='drink from', node=None, scenery=CAULDRON):
    return {'op': 'interact', 'type': SCENERY, 'id': scenery, 'option': option, 'node': node or ['scenery', 0]}


def case(name, actions, sweep=None, stage=40, registered=True, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('scenery', SCENERIES)
    out.setdefault('npcs', [307])
    out.setdefault('questRandom', [0])  # finish's jingle draw
    out['questClasses'] = [QUEST] if registered else []
    out['questStages'] = {str(INDEX): stage}
    return out, sweep


def cases():
    yield case('registration', [DEFINE], 0)
    yield case('stage 40: drink', [DEFINE, drink()], 1)
    yield case('stage 40: drink twice', [DEFINE, drink(), drink()], 2)
    for stage in [0, 20, 39, 41, 100]:
        yield case(f'stage {stage}: drink', [DEFINE, drink()], 1, stage=stage)
    yield case('the quest unregistered', [DEFINE, drink()], None, registered=False)
    yield case("the option's case", [DEFINE, drink('Drink from'), drink('DRINK FROM')], None)
    yield case('other options', [DEFINE, drink('drink'), drink('examine')], None)
    yield case('another scenery', [DEFINE, drink(scenery=2025, node=['scenery', 1])], None)
    yield case('drink on an npc', [DEFINE, drink(node=['npc', 0])], None)
    yield case('before registration', [drink()], None)
    yield case('registered twice', [DEFINE, DEFINE, drink()], None)
