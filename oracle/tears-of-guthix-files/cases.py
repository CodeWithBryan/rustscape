"""Cases for tears-of-guthix-files: what the original Juna's dialogue (JunaDialogue, JunaDialogueFile) does, recorded by
its generate.py. The listener cases (TearsOfGuthixListeners) are oracle/tears-of-guthix-listeners's, built by the same
generator from `listener_cases()` here (each corpus is one listener port's).

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, items, inventory, the bank's `remove` flag,
`worn` equipment by slot, `levels`, `attrs`) plus the quest kit's `questClasses` (TearsOfGuthix), `questStages` and
`questPoints`, this topic's `now` (the quest package's clock) and `totalXp`, the listener kit's `scenery` and its
`actions`: `define` (class), `interact` (type, id, option, node), `use` (type, usedId, withId, used, with), `dest`,
`at` (the player's location), the dialogue kit's `handle` (Continue; an option is its button) and `close`. `sweep`
is the index of an action whose recorded calls each fail once in turn, or None.

The saved attributes are keyed as the quest names them ("/save:quest:..."): the kit's getAttribute reads the key as
given, where the original's GameAttributes strips "/save:" from both the save and the read, so the same value is
answered either way.
"""

PKG = 'content.region.misthalin.lumbridge.quest.tearsofguthix.'
QUEST = PKG + 'TearsOfGuthix'
DIALOGUE = PKG + 'JunaDialogue'
LISTENERS = PKG + 'TearsOfGuthixListeners'
INDEX = 120  # TearsOfGuthix's index
ITEM, SCENERY, NPC = 0, 1, 2  # IntType ordinals
JUNA, JUNA_ALT, JUNA_NPC = 31302, 31303, 2023
ROCKS_UP, ROCKS_DOWN = 6673, 6672
LIGHT_CREATURE = 2021
LANTERN, LANTERN_LIT, SAPPHIRE_LANTERN, SAPPHIRE_LANTERN_LIT = 4548, 4549, 4701, 4702
SAPPHIRE, LENS, MAGIC_STONE, CHISEL, BOWL = 1607, 4542, 4703, 1755, 4704
DAY = 86400000
XP = '/save:quest:tearsofguthix-previousxpamount'
QP = '/save:quest:tearsofguthix-previousquestpoints'
FIREMAKING, CRAFTING, MINING, SMITHING = 11, 12, 14, 13
MET = {str(FIREMAKING): 49, str(CRAFTING): 20, str(MINING): 20}
FULL = {str(1000 + i): 1 for i in range(28)}
# Every skill's level: the light creature's hasRequirement(While Guthix Sleeps), an unregistered quest, evaluates its
# requirements (and theirs) in full, skills included.
ALL = {str(s): 1 for s in range(25)}
ALL.update(MET)
MAXED = {str(s): 99 for s in range(25)}

_KIT = (
    'compiled unchanged on JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28 over the listener kit with the quest kit '
    'overlay (oracle/quest-kit/stand-ins, TearsOfGuthix registered through ClassScanner\'s QUEST branch) and '
    "oracle/tears-of-guthix-files's stand-ins (the quest package's System clock answered from the case, a recorded "
    'TearsOfGuthixMinigame.startGame, LightCreatureBehavior.moveLightCreature and ForceMovement.run). '
)
SCOPE = (
    'content/region/misthalin/lumbridge/quest/tearsofguthix/JunaDialogue.kt (JunaDialogue and JunaDialogueFile), '
    'with TearsOfGuthix.kt, ' + _KIT +
    'The cases walk Juna (both sceneries\' talk-to) at stage 0 with the requirements unmet (each '
    'of the four in turn) and met (the story and its stage 1, not now, the tears\' story back to the menu), at '
    'stage 1 with and without the bowl (the light-creatures\' story, the tears\', not now; the bowl given and the '
    'quest finished, the removal refused), at stage 100 with each of the four branches (a week not passed, too few '
    'adventures, both, neither; a quest point or the XP counted since the last visit), the hands free or a weapon or '
    'shield worn, and not now; closing mid-way, Continues past the ends and failure sweeps. Not the minigame '
    '(TearsOfGuthixMinigame: its tab, walk, global tick and rewards), packet bytes or a live session.'
)
LISTENER_SCOPE = (
    'content/region/misthalin/lumbridge/quest/tearsofguthix/TearsOfGuthixListeners.kt, with TearsOfGuthix.kt, ' + _KIT +
    'The cases walk the rocks climbed from either side, the lantern swaps both ways and their lit '
    'refusals, the stone carved into a bowl, the sapphire lantern on a light creature from either side of the chasm '
    "(While Guthix Sleeps, unregistered, judged by its requirements: unmet, and met with every level 99, whose menu "
    'crosses from either side or goes into the chasm) and its destination override; Continues past the ends and '
    'failure sweeps. Not LightCreatureBehavior or LightCreatureNPC, the mining messages, packet bytes or a live '
    'session.'
)

NEEDED_EVENTS = ['TearsOfGuthixMinigame.startGame', 'now', 'totalXp', 'ContentAPI.rewardXP']
LISTENER_NEEDED_EVENTS = ['ForceMovement.run', 'ContentAPI.forceMove', 'LightCreatureBehavior.moveLightCreature',
                          'removeItem', 'ContentAPI.addItemOrDrop', 'apiMessage']


def H(*bs):
    return [{'op': 'handle', 'b': b} for b in bs]


def O(n):
    """Option n of an options interface: its button n + 1 (the first line is the title)."""
    return H(n + 1)


def C(n=1):
    return H(*[1] * n)


def TALK(scenery=JUNA):
    return [{'op': 'define', 'class': DIALOGUE},
            {'op': 'interact', 'type': SCENERY, 'id': scenery, 'option': 'talk-to', 'node': ['scenery', 0]}]


def case(name, actions, sweep=None, stage=0, **world):
    out = dict(name=name, actions=actions)
    out.setdefault('npcs', [JUNA_NPC, LIGHT_CREATURE])
    out.setdefault('scenery', [[JUNA, 3252, 9517, 2], [ROCKS_UP, 3241, 9503, 2], [ROCKS_DOWN, 3240, 9527, 2]])
    out.setdefault('unstackable', [LANTERN, LANTERN_LIT, SAPPHIRE_LANTERN, SAPPHIRE_LANTERN_LIT, SAPPHIRE, LENS,
                                   MAGIC_STONE, CHISEL, BOWL] + [1000 + i for i in range(28)])
    out['questClasses'] = [QUEST]
    out['questStages'] = {str(INDEX): stage}
    out['levels'] = dict(MET)
    out['totalXp'] = 0
    out['bank'] = {'remove': True}
    out['worn'] = {}  # the kit's equipment (the native model needs the key)
    out['questRandom'] = [0]  # finish's jingle draw (unrecorded by the oracle)
    out.update(world)
    return out, sweep


def walk(name, presses, stage=0, swept=(), start=None, **world):
    """Each prefix of `presses` (the actions after the talk), the talk swept on the empty prefix and each index of
    `swept` (a press number from 1) on its prefix."""
    start = TALK() if start is None else start
    for n in range(len(presses) + 1):
        sweep = len(start) - 1 if n == 0 else (len(start) - 1 + n if n in swept else None)
        yield case(f'{name} {n}', start + presses[:n], sweep, stage=stage, **world)


def use(used, with_id, type_=ITEM, used_node=('item', 0), with_node=('item', 1)):
    return {'op': 'use', 'type': type_, 'usedId': used, 'withId': with_id, 'used': list(used_node),
            'with': list(with_node)}


def listen(*actions):
    return [{'op': 'define', 'class': LISTENERS}] + list(actions)


def at(x, y, z=2):
    return {'op': 'at', 'at': [x, y, z]}


def juna_cases():
    # Stage 0: the requirements, each unmet in turn, then met.
    yield from walk('stage 0, no quest points', C(3), 0, (1,), questPoints=42)
    for skill in (FIREMAKING, CRAFTING, MINING):
        levels = dict(MET)
        levels[str(skill)] -= 1
        yield from walk(f'stage 0, skill {skill} too low', C(2), 0, (), questPoints=43, levels=levels)
    story = C(6)
    yield from walk('stage 0, the talk', story, 0, (1, 6), questPoints=43)
    yield from walk('stage 0, the talk (the other Juna)', C(1), 0, (), questPoints=43, start=TALK(JUNA_ALT))
    yield from walk('stage 0, okay', story + O(1) + C(7), 0, (7, 8, 14), questPoints=43)
    yield from walk('stage 0, not now', story + O(2) + C(1), 0, (7,), questPoints=43)
    yield from walk('stage 0, the tears', story + O(3) + C(10) + O(2), 0, (7, 17), questPoints=43)
    yield from walk('stage 0, an unlisted button', story + H(9) + C(1), 0, (), questPoints=43)
    yield case('stage 0, closed', TALK() + story + [{'op': 'close'}] + C(2), None, 0, questPoints=43)
    # Stage 1.
    yield from walk('stage 1, no bowl, the cave', C(1) + O(1) + C(7), 1, (1, 2))
    yield from walk('stage 1, no bowl, the tears', C(1) + O(2) + C(9), 1, (2,))
    yield from walk('stage 1, no bowl, not now', C(1) + O(3) + C(1), 1, (2,))
    bowl = {'inventory': {str(BOWL): 1}, 'items': [[BOWL, 1]]}
    yield from walk('stage 1, the bowl', C(4), 1, (1, 2, 3, 4), questPoints=43, **bowl)
    yield from walk('stage 1, the bowl not removed', C(4), 1, (4,), questPoints=43, bank={'remove': False}, **bowl)
    # Stage 100: the four branches.
    tell = C(1) + O(1) + C(3)
    week, xp = 7 * DAY, 100000
    branches = [
        ('a week not passed, no adventures', dict(now=0), C(3), (1, 2, 3)),
        ('no adventures', dict(now=week), C(2), (1, 2)),
        ('a week not passed, the XP gained', dict(now=2 * DAY, totalXp=xp), C(1), (1,)),
        ('a week not passed, a quest point gained', dict(now=DAY, questPoints=5, attrs={QP: 4}), C(1), ()),
        ('the XP since the last visit', dict(now=week, totalXp=xp + 5, attrs={XP: 6}), C(2), ()),
    ]
    for name, world, rest, swept in branches:
        yield from walk(f'stage 100, {name}', tell + rest, 100, tuple(5 + s for s in (0,) + swept), **world)
    ready = dict(now=week, totalXp=xp)
    yield from walk('stage 100, hands free', tell + C(3), 100, (5, 6, 7, 8), **ready)
    yield from walk('stage 100, a quest point, hands free', tell + C(3), 100, (),
                    now=8 * DAY, questPoints=44, attrs={QP: 43})
    for slot, worn in (('3', [1277, 1]), ('5', [1171, 1])):
        yield from walk(f'stage 100, slot {slot} worn', tell + C(2), 100, (6, 7), worn={slot: worn}, **ready)
    yield from walk('stage 100, not now', C(1) + O(2) + C(1), 100, (2,))
    yield case('stage 100, closed', TALK() + tell + [{'op': 'close'}] + C(2), None, 100, **ready)
    for stage in (2, 50, 99):
        yield from walk(f'stage {stage} (no clause)', C(1), stage, ())
    yield case('before registration', TALK()[1:], None, 0)


def listener_cases():
    yield case('registration', listen(), 0)
    rocks_up = {'op': 'interact', 'type': SCENERY, 'id': ROCKS_UP, 'option': 'climb', 'node': ['scenery', 1]}
    rocks_down = {'op': 'interact', 'type': SCENERY, 'id': ROCKS_DOWN, 'option': 'climb', 'node': ['scenery', 2]}
    for x in (3240, 3241, 3242):
        yield case(f'rocks 6673 from x {x}', listen(at(x, 9503), rocks_up), 2)
    for x in (3238, 3239, 3240):
        yield case(f'rocks 6672 from x {x}', listen(at(x, 9527), rocks_down), 2)
    swaps = [
        ('the sapphire into the lantern', LANTERN, SAPPHIRE),
        ('the lens into the sapphire lantern', SAPPHIRE_LANTERN, LENS),
        ('the sapphire into the lit lantern', LANTERN_LIT, SAPPHIRE),
        ('the lens into the lit sapphire lantern', SAPPHIRE_LANTERN_LIT, LENS),
        ('the stone carved', MAGIC_STONE, CHISEL),
    ]
    for name, used, with_id in swaps:
        items = [[used, 1], [with_id, 1]]
        inventory = {str(used): 1, str(with_id): 1}
        yield case(name, listen(use(used, with_id)), 1, items=items, inventory=inventory)
        yield case(f'{name}, swapped', listen(use(with_id, used, used_node=('item', 1), with_node=('item', 0))), 1,
                   items=items, inventory=inventory)
        yield case(f'{name}, not removed', listen(use(used, with_id)), None, items=items, inventory=inventory,
                   bank={'remove': False})
        full = dict(FULL)
        full.pop('1000')
        full.pop('1001')
        full.update(inventory)
        yield case(f'{name}, a full inventory', listen(use(used, with_id)), None, items=items, inventory=full)
    light = lambda: use(SAPPHIRE_LANTERN_LIT, LIGHT_CREATURE, NPC, with_node=('npc', 1))  # noqa: E731
    lantern = dict(items=[[SAPPHIRE_LANTERN_LIT, 1]], inventory={str(SAPPHIRE_LANTERN_LIT): 1})
    for y in (9516, 9517, 9530):
        yield case(f'the light creature from y {y}', listen(at(3230, y), light()), 2, levels=ALL, **lantern)
    # Every requirement of While Guthix Sleeps met: the menu, across (from either side) and into the chasm.
    maxed = dict(levels=MAXED, questPoints=300, stage=100, **lantern)
    yield case('the light creature, the requirements met', listen(at(3230, 9520), light()), 2, **maxed)
    for y, button in ((9520, 1), (9520, 2), (9510, 2), (9520, 3), (9520, 4)):
        yield case(f'the light creature, the requirements met, button {button} from y {y}',
                   listen(at(3230, y), light()) + H(button), 3, **maxed)
    yield case('the unlit lantern on the light creature',
               listen(use(SAPPHIRE_LANTERN, LIGHT_CREATURE, NPC, with_node=('npc', 1))), None,
               levels=ALL, items=[[SAPPHIRE_LANTERN, 1]], inventory={str(SAPPHIRE_LANTERN): 1})
    yield case('the light creature destination', listen(at(3230, 9520),
                                                       {'op': 'dest', 'type': NPC, 'id': LIGHT_CREATURE,
                                                        'option': 'use', 'node': ['npc', 1]}), 2)
    yield case('the light creature talk destination', listen(
        {'op': 'dest', 'type': NPC, 'id': LIGHT_CREATURE, 'option': 'talk-to', 'node': ['npc', 1]}), None)


def cases():
    yield from juna_cases()
