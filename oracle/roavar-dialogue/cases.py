"""Cases for roavar-dialogue: what the original RoavarDialogue (and the RoavarDialogueFile its quest topic opens) does,
recorded by oracle/roavar-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, inventory, ...) plus the quest kit's
`questClasses` (CreatureOfFenkenstrain, registered through ClassScanner's QUEST branch) and `questStages`. Actions:
`register` (the dialogue), `openId` (Talk-to), `openArgs`, `handle` (Continue; an option is its button + 1) and
`close`. `sweep` is the index of an action whose recorded calls each fail once in turn, or None.
"""

CLASS = 'content.region.morytania.canifis.dialogue.RoavarDialogue'
QUEST = 'content.region.morytania.quest.creatureoffenkenstrain.CreatureOfFenkenstrain'
NPC = 1042
INDEX = 41  # CreatureOfFenkenstrain's index
COINS, MEAD, BRAIN = 995, 2955, 4199
FULL = {str(1000 + i): 1 for i in range(28)}

SCOPE = (
    'content/region/morytania/canifis/dialogue/RoavarDialogue.kt with '
    'content/region/morytania/quest/creatureoffenkenstrain/RoavarDialogueFile.kt and CreatureOfFenkenstrain.kt '
    'compiled unchanged on JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28 over the dialogue content kit with the quest '
    "kit overlay (oracle/quest-kit/stand-ins: a Player whose QuestRepository is the original, registering "
    "CreatureOfFenkenstrain through ClassScanner's QUEST branch): the dialogue-dsl build with the kit stand-ins. "
    "Registration is ClassScanner's DIALOGUE branch (the no-argument constructor, init()); talking is "
    'DialogueInterpreter.open(id, npc). The cases walk every topic at quest stages 0, 2 (the food topic shown: '
    'RoavarDialogueFile(1) and its brain, bought with 50 coins, too few, not removed, not hungry), 3 and 100 and '
    'unregistered; the beer with 5 coins or more (removed, not removed), too few and declined; the gossip and '
    'nothing; a full inventory; closing mid-way, opening with an id or nothing, Continues past the ends, unlisted '
    'buttons and failure sweeps. Stages 30 and 42 (the silver sickle) are unreachable and not walked. Not packet '
    'bytes, real interfaces or definitions, or a live session.'
)

NEEDED_EVENTS = ['ContentAPI.addItemOrDrop', 'removeItem', 'ContentAPI.inInventory']

REGISTER = {'op': 'register', 'class': CLASS}
TALK = {'op': 'openId', 'key': NPC, 'npc': 0}
START = [REGISTER, TALK]


def H(b):
    return {'op': 'handle', 'b': b}


def O(n):
    """Option n of an options interface: its button n + 1 (the first line is the title)."""
    return H(n + 1)


def C(n):
    return [H(1)] * n


def case(name, actions, sweep=None, stage=0, registered=True, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', [NPC])
    out.setdefault('unstackable', [MEAD, BRAIN] + [1000 + i for i in range(28)])
    out.setdefault('stackable', [COINS])
    out['questClasses'] = [QUEST] if registered else []
    out['questStages'] = {str(INDEX): stage}
    return out, sweep


def walk(name, actions, depth, swept=(), **kw):
    """`actions`, then Continue up to `depth` times: one case per prefix (the last a Continue past the end); the
    prefixes whose Continue count is in `swept` sweep their last action."""
    for n in range(depth + 1):
        path = actions + C(n)
        yield case(f'{name}: {n} continues', path, len(path) - 1 if n in swept else None, **kw)


def cases():
    menu = START + C(2)
    for stage in (0, 2, 3, 100):
        s = f'stage {stage}'
        yield from walk(s, START, 3, (0, 1, 2, 3), stage=stage)
        food = stage == 2
        last = 5 if food else 4
        for o in range(1, last + 1):
            yield from walk(f'{s}: topic {o}', menu + [O(o)], 4, (0, 1, 2), stage=stage)
        yield case(f'{s}: an unlisted topic button', menu + [H(9)], len(menu), stage=stage)
    yield from walk('unregistered', START, 3, (0, 1, 2), registered=False)
    yield case('unregistered: the topics', menu, len(menu) - 1, registered=False)
    # The beer.
    beer = menu + [O(1)] + C(2)
    for coins, bank, tag in [(5, True, '5 coins'), (40, True, '40 coins'), (5, False, 'the coins not removed'),
                             (4, True, '4 coins'), (0, True, 'no coins')]:
        world = dict(inventory={str(COINS): coins} if coins else {})
        if bank:
            world['bank'] = {'remove': True}
        yield from walk(f'beer, {tag}: yes', beer + [O(1)], 4, (0, 1, 2, 3), **world)
        yield from walk(f'beer, {tag}: no', beer + [O(2)], 3, (0, 1, 2), **world)
        yield case(f'beer, {tag}: an unlisted button', beer + [H(9)], len(beer), **world)
        yield case(f'beer, {tag}: an unlisted button, then Continue', beer + [H(9)] + C(1), None, **world)
    full = dict(FULL)
    full.pop('1000')
    full[str(COINS)] = 5
    yield from walk('beer, a full inventory', beer + [O(1)], 3, (1, 2), inventory=full, bank={'remove': True})
    yield case('beer, closed at the options', beer + [{'op': 'close'}], 0)
    # The food at stage 2: RoavarDialogueFile(1).
    food = menu + [O(3)]
    yield from walk('food', food, 8, (0, 1, 2, 3, 4, 5, 6, 7, 8), stage=2)
    buy = food + C(6)
    for coins, bank, tag in [(50, True, '50 coins'), (120, True, '120 coins'), (50, False, 'not removed'),
                             (49, True, '49 coins')]:
        world = dict(inventory={str(COINS): coins}, stage=2)
        if bank:
            world['bank'] = {'remove': True}
        yield from walk(f'food, {tag}: buy', buy + [O(1)], 3, (0, 1, 2, 3), **world)
    yield from walk('food: not hungry', buy + [O(2)], 2, (0, 1, 2), stage=2)
    yield case('food: an unlisted button', buy + [H(9)], len(buy), stage=2)
    full = dict(FULL)
    full.pop('1000')
    full[str(COINS)] = 60
    yield from walk('food, a full inventory', buy + [O(1)], 2, (1,), stage=2, inventory=full, bank={'remove': True})
    yield case('food, closed mid-way', food + C(2) + [{'op': 'close'}], None, stage=2)
    # Opening with an NPC id, and with none; closing at once.
    yield case('opened with an id', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': [NPC]}], 1)
    yield case('opened with nothing', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': []}], 1)
    yield case('closed at once', START + [{'op': 'close'}], 2)
