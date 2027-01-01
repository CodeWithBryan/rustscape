"""Cases for fenkenstrain-files: what the original Creature of Fenkenstrain dialogue files do when they are opened
(`openDialogue(player, File(...), npc)`), recorded by its generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, inventory, equipment) plus the quest kit's
`questClasses` (CreatureOfFenkenstrain) and `questStages`, and its `actions`: the listener kit's `openFileArgs` (the
file built by reflection from its class and constructor arguments, opened with openDialogue), the dialogue kit's
`handle` (Continue; an option is its button) and `close`. `sweep` is the index of an action whose recorded calls each
fail once in turn, or None.
"""

PKG = 'content.region.morytania.quest.creatureoffenkenstrain.'
QUEST = PKG + 'CreatureOfFenkenstrain'
INDEX = 41  # CreatureOfFenkenstrain's index
# The NPC each file is opened with: the bookcases' with none, Roavar's with Roavar, the gardener's with the ghost.
NPC = {'BookcaseWestDialogueFile': None, 'BookcaseEastDialogueFile': None, 'RoavarDialogueFile': 1042,
       'GardenerGhostDialogueFile': 1675}
MARBLE, OBSIDIAN, BRAIN, COINS, GHOSTSPEAK, SHED_KEY = 4187, 4188, 4199, 995, 552, 4186
FULL = {str(1000 + i): 1 for i in range(28)}

SCOPE = (
    'content/region/morytania/quest/creatureoffenkenstrain/BookcaseDialogueFile.kt (BookcaseWestDialogueFile, '
    'BookcaseEastDialogueFile, ChimneySweepingOnABudgetBook), RoavarDialogueFile.kt and GardenerGhostDialogue.kt '
    '(its GardenerGhostDialogueFile; the plugin compiled, not opened), with CreatureOfFenkenstrain.kt, compiled '
    'unchanged on JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28 over the listener kit with the quest kit overlay '
    "(oracle/quest-kit/stand-ins, CreatureOfFenkenstrain registered through ClassScanner's QUEST branch) and this "
    "topic's stand-ins (BookInterface's pageSetup recorded, not run; a compile-only GardenerGhostNPC); each file is "
    "opened through the listener kit's openFileArgs (openDialogue with its NPC, the bookcases' without one). The cases "
    "walk the west bookcase's four books (the fourth's marble amulet, a full inventory), the east bookcase's four "
    "(the opposite gender's insights for a male and a female player, the chimney book's page setup, the obsidian "
    "amulet at stage 2 and the empty compartment elsewhere, Continued again), Roavar's file with each of its four "
    "arguments (the brain bought with 50 coins or more, too few coins, no room, not hungry), the gardener's file "
    "without the Amulet of Ghostspeak, at every stage it names with each option its menu shows (the shed key and the "
    "mould at stage 4, the name below 4; the head's story ending in the GardenerGhostNPC cast, which fails for the "
    "kit's plain NPC) and at a stage it does not name; closing mid-way, Continues past the ends, unlisted buttons and "
    'failure sweeps. Not the bookcases\' or the ghost\'s listeners (a live-only binding), the book\'s pages, packet '
    'bytes or a live session.'
)

NEEDED_EVENTS = ['BookInterface.pageSetup', 'ContentAPI.addItemOrDrop', 'removeItem', 'containsAtLeastOneItem']


def OPEN(file, args=()):
    a = {'op': 'openFileArgs', 'class': PKG + file, 'args': list(args)}
    if NPC[file] is not None:
        a['npc'] = 0
    return [a]


def H(*bs):
    return [{'op': 'handle', 'b': b} for b in bs]


def O(n):
    """Option n of an options interface: its button n + 1 (the first line is the title)."""
    return H(n + 1)


def C(n=1):
    return H(*[1] * n)


def case(name, file, actions, sweep=None, stage=0, registered=True, args=(), **world):
    out = dict(name=f'{file}{list(args) if args else ""} {name}', actions=actions)
    out['npcs'] = [] if NPC[file] is None else [NPC[file]]
    out.setdefault('unstackable', [MARBLE, OBSIDIAN, BRAIN, SHED_KEY] + [1000 + i for i in range(28)])
    out.setdefault('stackable', [COINS])
    out['questClasses'] = [QUEST] if registered else []
    out['questStages'] = {str(INDEX): stage}
    out.update(world)
    return out, sweep


def walk(file, name, presses, stage=0, swept=(), args=(), **world):
    """Each prefix of `presses` (the actions after the open), the open swept on the empty prefix and each index of
    `swept` (a press number from 1) on its prefix."""
    start = OPEN(file, args)
    for n in range(len(presses) + 1):
        sweep = 0 if n == 0 else (n if n in swept else None)
        yield case(f'{name} {n}', file, start + presses[:n], sweep, stage=stage, args=args, **world)


def cases():
    w = 'BookcaseWestDialogueFile'
    for o in (1, 2, 3):
        yield from walk(w, f'book {o}', O(o) + C(2), 2, (1,))
    yield from walk(w, 'book 4', O(4) + C(3), 2, (1, 2))
    yield from walk(w, 'book 4 at stage 0', O(4) + C(2), 0)
    yield from walk(w, 'book 4, full', O(4) + C(2), 2, (2,), inventory=FULL)
    yield from walk(w, 'an unlisted button', O(5) + C(1), 2)
    yield case('closed', w, OPEN(w) + [{'op': 'close'}] + C(2), None, stage=2)
    e = 'BookcaseEastDialogueFile'
    for male in (True, False):
        yield from walk(e, f'book 1 (male {male})', O(1) + C(2), 2, (1,), male=male)
    yield from walk(e, 'book 2', O(2) + C(2), 2, (1,))
    for stage in (2, 0, 1, 3, 100):
        yield from walk(e, f'book 3 at stage {stage}', O(3) + C(3), stage, (1, 2) if stage in (2, 3) else ())
    yield from walk(e, 'book 3, full', O(3) + C(2), 2, (2,), inventory=FULL)
    yield from walk(e, 'book 4', O(4) + C(2), 2, (1,))
    yield from walk(e, 'the title line', H(1) + C(1), 2)
    yield case('closed', e, OPEN(e) + [{'op': 'close'}] + C(2), None, stage=2)
    r = 'RoavarDialogueFile'
    for arg in (0, 3, 4):
        yield from walk(r, 'alone', C(2), 2, (1,), args=(arg,))
    yield from walk(r, 'alone', C(2), 2, (1,))
    for arg in (1, 2):
        buy = C(5) + O(1) + C(3)
        yield from walk(r, 'buy, 50 coins', buy, 2, tuple(range(1, 11)), args=(arg,), inventory={str(COINS): 50},
                        bank={'remove': True})
        yield from walk(r, 'buy, 120 coins', buy, 2, (7,), args=(arg,), inventory={str(COINS): 120},
                        bank={'remove': True})
        yield from walk(r, 'buy, the coins not removed', buy, 2, (7,), args=(arg,), inventory={str(COINS): 50})
        yield from walk(r, 'buy, 49 coins', buy, 2, (7,), args=(arg,), inventory={str(COINS): 49})
        yield from walk(r, 'not hungry', C(5) + O(2) + C(2), 2, (6, 7), args=(arg,))
        yield from walk(r, 'an unlisted topic', C(5) + O(3) + C(1), 2, args=(arg,))
    full = dict(FULL)
    full[str(COINS)] = 60
    full.pop('1000')
    yield from walk(r, 'buy, no room', C(5) + O(1) + C(3), 2, (7,), args=(2,), inventory=full, bank={'remove': True})
    yield case('closed', r, OPEN(r, (2,)) + C(2) + [{'op': 'close'}] + C(2), None, stage=2, args=(2,))
    g = 'GardenerGhostDialogueFile'
    amulet = {'equipment': {str(GHOSTSPEAK): 1}}
    yield from walk(g, 'no amulet', C(2), 4, (1,))
    yield from walk(g, 'the amulet in the inventory', C(2), 4, (), inventory={str(GHOSTSPEAK): 1})
    # The menu: Fenkenstrain, [the key and the mould at 4], the head, [the name below 4].
    fenky, head, name = 14, 7, 9
    for stage in (0, 1, 2, 3, 4, 5, 6, 7, 8, 100):
        yield from walk(g, f'stage {stage}', [], stage, (), **amulet)
        menu = ['fenky'] + (['key', 'mould'] if stage == 4 else []) + ['head'] + (['name'] if stage < 4 else [])
        depth = {'fenky': fenky, 'key': 3, 'mould': 6, 'head': head, 'name': name}
        for o, topic in enumerate(menu, 1):
            swept = tuple(range(1, depth[topic] + 2)) if stage in (3, 4) else ((1,) if stage == 0 else ())
            yield from walk(g, f'stage {stage} {topic}', O(o) + C(depth[topic] + 1), stage, swept, **amulet)
        yield case(f'stage {stage} an unlisted button', g, OPEN(g) + H(9) + C(1), None, stage=stage, **amulet)
    yield from walk(g, 'stage 4 key, full', O(2) + C(4), 4, (3, 4), inventory=FULL, **amulet)
    for stage in (9, 50, -1):
        yield from walk(g, f'stage {stage} (no clause)', C(1), stage, (), **amulet)
    yield case('stage 4 closed', g, OPEN(g) + O(1) + [{'op': 'close'}] + C(2), None, stage=4, **amulet)
    yield case('unregistered', g, OPEN(g) + C(2), 0, registered=False, **amulet)
