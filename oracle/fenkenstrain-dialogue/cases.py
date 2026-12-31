"""Cases for fenkenstrain-dialogue: what the original DrFenkenstrainDialogue (and the DrFenkenstrainDialogueFile it
opens) does, recorded by oracle/fenkenstrain-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, `inventory`, `attributes`, ...) plus the
quest kit's `questClasses` (CreatureOfFenkenstrain, registered through ClassScanner's QUEST branch) and
`questStages`. Actions: `register` (the dialogue), `openId` (Talk-to), `openArgs`, `handle` (Continue; an option is
its button).
"""

CLASS = 'content.region.morytania.quest.creatureoffenkenstrain.DrFenkenstrainDialogue'
QUEST = 'content.region.morytania.quest.creatureoffenkenstrain.CreatureOfFenkenstrain'
NPC = 1670
INDEX = 41  # CreatureOfFenkenstrain's index
ARMS, LEGS, TORSO, HEAD, NEEDLE, THREAD, TOWER_KEY = 4195, 4196, 4194, 4198, 1733, 1734, 4185
A = '/save:quest:creatureoffenkenstrain-'
PARTS = [(ARMS, A + 'arms'), (LEGS, A + 'legs'), (TORSO, A + 'torso'), (HEAD, A + 'decaphead')]
SAVED = {key: key[len('/save:'):] for _, key in PARTS + [(0, A + 'needle'), (0, A + 'thread')]}

SCOPE = (
    'content/region/morytania/quest/creatureoffenkenstrain/DrFenkenstrainDialogue.kt compiled unchanged on JDK 11 '
    'with Kotlin 1.8.20 and ConstLib 1.4.28 over the dialogue content kit with the quest kit overlay '
    "(oracle/quest-kit/stand-ins: a Player whose QuestRepository is the original, registering CreatureOfFenkenstrain "
    "through ClassScanner's QUEST branch): the dialogue-dsl build (its unchanged dialogue core and DSLs, inserted "
    'original text and recording stand-ins) with the kit stand-ins. Registration is ClassScanner\'s DIALOGUE branch '
    '(the no-argument constructor, init()); talking is DialogueInterpreter.open(id, npc) for each of the three ids. '
    'The cases walk every clause of the builder file: stage 0; stage 1 with both answers recorded in every pair (the '
    'job given only for Braindead and Grave-digging) and No; stage 2 with each menu option, the body parts held '
    'alone, together, already given or none, held at once with all given; stage 3 with the needle and thread held, '
    'short and given; stages 4 to 8 and 100 (the tower key added at 5), stages no clause names, a female player, the '
    'quest unregistered, opening with an id or nothing, Continues past the end, unlisted buttons and failure sweeps. '
    'Not packet bytes, real interfaces or definitions, or a live session.'
)

NEEDED_EVENTS = ['ContentAPI.addItemOrDrop', 'ContentAPI.inInventory', 'removeItem', 'setVarp']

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
    out.setdefault('unstackable', [ARMS, LEGS, TORSO, HEAD, NEEDLE, TOWER_KEY])
    out.setdefault('stackable', [THREAD])
    out['questClasses'] = [QUEST] if registered else []
    out['questStages'] = {str(INDEX): stage}
    return out, sweep


def walk(name, actions, depth, swept=(), **kw):
    """`actions`, then Continue up to `depth` times: one case per prefix (the last a Continue past the end); the
    prefixes whose Continue count is in `swept` sweep their last action."""
    for n in range(depth + 1):
        path = actions + C(n)
        yield case(f'{name}: {n} continues', path, len(path) - 1 if n in swept else None, **kw)


def given(*keys):
    return {SAVED[k]: True for k in keys}


def cases():
    yield from walk('stage 0', START, 3, (0, 2, 3))
    # Stage 1: the interview.
    yield from walk('stage 1', START, 2, (0, 1))
    menu = START + C(1)
    yield from walk('stage 1: no', menu + [O(2)], 1, (0, 1), stage=1)
    yield from walk('stage 1: yes', menu + [O(1)], 4, (1, 4), stage=1)
    first = menu + [O(1)] + C(4)
    for a in range(1, 5):
        yield from walk(f'stage 1: first {a}', first + [O(a)], 3, (0, 3) if a == 4 else (), stage=1)
        second = first + [O(a)] + C(3)
        for b in range(1, 5):
            ok = a == 4 and b == 4
            yield from walk(f'stage 1: answers {a} {b}', second + [O(b)], 15 if ok else 3,
                            (0, 1, 2, 14, 15) if ok else ((0, 2, 3) if a == b else ()), stage=1)
    yield case('stage 1: the first menu, an unlisted button', menu + [H(9)], len(menu), stage=1)
    yield case('stage 1: the answers menu, an unlisted button', first + [H(9)], len(first), stage=1)
    yield from walk('stage 1: hired as a female', first + [O(4)] + C(3) + [O(4)], 3, (2, 3), stage=1, male=False)
    # Stage 2: the menu without parts (five options) and its every option.
    yield from walk('stage 2', START, 1, (0, 1), stage=2)
    for n, depth in [(1, 4), (2, 3), (3, 6), (4, 2), (5, 1)]:
        yield from walk(f'stage 2 none: option {n}', START + [O(n)], depth, (0, depth), stage=2)
    yield case('stage 2 none: an unlisted button', START + [H(9)], 1, stage=2)
    # Each part held alone, then all four, then some given and the rest held, all given.
    for item, key in PARTS:
        inv = {str(item): 1}
        yield from walk(f'stage 2 holding {item}', START + [O(1)], 3, (0, 1, 2), stage=2, inventory=inv)
        yield from walk(f'stage 2 holding {item}, already given', START + [O(1)], 2, (0, 1), stage=2,
                        inventory={str(ARMS if item != ARMS else LEGS): 1}, attrs=given(key))
    every = {str(i): 1 for i, _ in PARTS}
    yield from walk('stage 2 holding all', START, 1, (1,), stage=2, inventory=every)
    yield from walk('stage 2 holding all: parts', START + [O(1)], 9, (1, 2, 3, 4, 5, 6, 7, 8, 9), stage=2,
                    inventory=every)
    yield case('stage 2 holding all: option 2', START + [O(2)] + C(3), None, stage=2, inventory=every)
    yield from walk('stage 2: three given, the head held', START + [O(1)], 5, (1, 2, 4, 5), stage=2,
                    inventory={str(HEAD): 1}, attrs=given(*[k for i, k in PARTS if i != HEAD]))
    yield from walk('stage 2: all given', START + [O(1)], 4, (1, 3, 4), stage=2,
                    attrs=given(*[k for _, k in PARTS]))
    yield from walk('stage 2: all given, all held', START + [O(1)], 4, (1,), stage=2, inventory=every,
                    attrs=given(*[k for _, k in PARTS]))
    yield from walk('stage 2: the old head held', START + [O(1)], 2, (), stage=2, inventory={'4197': 1})
    # Stage 3: the needle and the thread.
    sew = {str(NEEDLE): 1, str(THREAD): 5}
    yield from walk('stage 3', START, 18, (0, 1, 2, 3, 4, 15, 18), stage=3, inventory=sew)
    yield from walk('stage 3: the needle only', START, 3, (1, 2, 3), stage=3, inventory={str(NEEDLE): 1})
    yield from walk('stage 3: four threads', START, 3, (1, 2), stage=3, inventory={str(THREAD): 4})
    yield from walk('stage 3: six threads, a needle given', START, 15, (1, 2), stage=3, inventory={str(THREAD): 6},
                    attrs=given(A + 'needle'))
    yield from walk('stage 3: nothing', START, 2, (1, 2), stage=3)
    yield from walk('stage 3: both given', START, 14, (1, 2, 14), stage=3, attrs=given(A + 'needle', A + 'thread'))
    yield from walk('stage 3: as a female', START, 18, (9,), stage=3, inventory=sew, male=False)
    # Stages 4 to 8 and 100.
    yield from walk('stage 4', START, 3, (0, 2, 3), stage=4)
    yield from walk('stage 5', START, 11, (0, 1, 10, 11), stage=5)
    yield from walk('stage 5: no room', START, 11, (11,), stage=5, inventory={str(1000 + i): 1 for i in range(28)},
                    unstackable=[ARMS, LEGS, TORSO, HEAD, NEEDLE, TOWER_KEY] + [1000 + i for i in range(28)])
    yield from walk('stage 6', START, 3, (0, 3), stage=6)
    yield from walk('stage 7', START, 6, (0, 6), stage=7)
    for s in (8, 100):
        yield from walk(f'stage {s}', START, 3, (0, 3) if s == 8 else (), stage=s)
    for s in (9, 10, 99, -1):
        yield case(f'stage {s}: no clause', START, 1, stage=s)
        yield case(f'stage {s}: no clause, then Continue', START + C(1), None, stage=s)
    # The other ids.
    for npc in (1668, 1669):
        yield case(f'npc {npc}', [REGISTER, {'op': 'openId', 'key': npc, 'npc': 0}] + C(1), 1, npcs=[npc], stage=4)
    # Without the quest registered.
    yield case('unregistered', START + C(1), 1, registered=False)
    yield case('unregistered, then Continue', START + C(2), None, registered=False)
    # Opening with an NPC id, and with none.
    yield case('opened with an id', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': [NPC]}], 1)
    yield case('opened with nothing', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': []}], 1)
