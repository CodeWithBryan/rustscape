"""Cases for tree-gnome-village-dialogues: what the original Tree Gnome Village dialogue files do when
TreeGnomeVillageListeners' talk-to (or the ballista's fire) opens them (`openDialogue(player, File(), npc)`; the
ballista's without an NPC), recorded by its generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, `inventory`, `attrs`, `kdraws`, ...) plus the
quest kit's `questClasses` (TreeGnomeVillage) and `questStages`, and its `actions`: the listener kit's `at` (the
player's tile: Elkoy's side of the maze), `openFile` (the file built by reflection and opened with openDialogue), the
dialogue kit's `handle` (Continue; an option is its button) and `close`. `sweep` is the index of an action whose
recorded calls each fail once in turn, or None.
"""

PKG = 'content.region.kandarin.quest.tree.'
FILES = ['BallistaDialogue', 'CommanderMontaiDialogue', 'ElkoyDialogue', 'KhazardWarlordDialogue',
         'KingBolrenDialogue', 'LieutenantSchepburDialogue', 'LocalGnomeDialogue', 'RemsaiDialogue',
         'TrackerGnomeOneDialogue', 'TrackerGnomeTwoDialogue', 'TrackerGnomeThreeDialogue']
QUEST = PKG + 'TreeGnomeVillage'
INDEX = 125  # TreeGnomeVillage's index
ORB, ORBS, AMULET, LOGS = 587, 588, 589, 1511
NPC = {'BallistaDialogue': None, 'CommanderMontaiDialogue': 470, 'ElkoyDialogue': 5179,
       'KhazardWarlordDialogue': 477, 'KingBolrenDialogue': 469, 'LieutenantSchepburDialogue': 3817,
       'LocalGnomeDialogue': 484, 'RemsaiDialogue': 472, 'TrackerGnomeOneDialogue': 481,
       'TrackerGnomeTwoDialogue': 482, 'TrackerGnomeThreeDialogue': 483}
VILLAGE_SIDE = [2515, 3170, 0]  # y > 3161: Elkoy offers the way to the village
EXIT_SIDE = [2504, 3150, 0]
T1, T2, T3 = '/save:treegnome:tracker1', '/save:treegnome:tracker2', '/save:treegnome:tracker3'
# The x coordinate as the files read it (getAttribute without the /save: prefix; the kit's attributes keep keys as
# written, so a drawn answer set as "/save:treegnome:xcoord" is not read back in the same case).
XCOORD = 'treegnome:xcoord'

SCOPE = (
    'content/region/kandarin/quest/tree/{BallistaDialogue, CommanderMontaiDialogue, ElkoyDialogue, '
    'KhazardWarlordDialogue, KingBolrenDialogue, LieutenantSchepburDialogue, LocalGnomeDialogue, RemsaiDialogue, '
    'TrackerGnomeOneDialogue, TrackerGnomeTwoDialogue, TrackerGnomeThreeDialogue}.kt compiled unchanged on JDK 11 with '
    'Kotlin 1.8.20 and ConstLib 1.4.28 over the listener kit with the quest kit overlay (oracle/quest-kit/stand-ins, '
    "TreeGnomeVillage registered through ClassScanner's QUEST branch) and the Kandarin quest kit "
    "(oracle/kandarin-quests-kit); each file is opened as TreeGnomeVillageListeners opens it (openDialogue with its "
    "NPC; the ballista's without one) through the listener kit's openFile. The cases walk every quest-stage and "
    'inventory branch page by page with each option, the tracker attributes and the x-coordinate draw, Elkoy on both '
    "sides of the maze, the logs, orbs and amulet held or not, closing mid-way and Continues past the end, with failure "
    'sweeps. The pulses the files submit (Elkoy\'s travelCutscene, King Bolren\'s ceremony) are recorded as submitted, '
    'not run. Not TreeGnomeVillageListeners itself (a live-only binding), packet bytes or a live session.'
)

# Recorded call names the corpus must reach (the generator fails without them).
NEEDED_EVENTS = ['submitPulse', 'kotlinRandomRange']


def OPEN(file, at=None):
    out = [] if at is None else [{'op': 'at', 'at': at}]
    a = {'op': 'openFile', 'class': PKG + file, 'args': [], 'labeller': False}
    if NPC[file] is not None:
        a['npc'] = 0
    return out + [a]


def H(*bs):
    return [{'op': 'handle', 'b': b} for b in bs]


def C(n=1):
    return H(*[1] * n)


def case(name, file, actions, sweep=None, stage=0, registered=True, **world):
    out = dict(name=f'{file} {name}', actions=actions)
    out['npcs'] = [] if NPC[file] is None else [NPC[file]]
    out.setdefault('unstackable', [ORB, ORBS, AMULET, LOGS])
    out.setdefault('stackable', [])
    out['questClasses'] = [QUEST] if registered else []
    out['questStages'] = {str(INDEX): stage}
    out.update(world)
    return out, sweep


def walk(file, name, presses, swept=(), at=None, **world):
    """Each prefix of `presses` (buttons after the open), the open swept on the empty prefix and each index of
    `swept` (a press number from 1) on its prefix."""
    start = OPEN(file, at)
    for n in range(len(presses) + 1):
        sweep = len(start) - 1 if n == 0 else (len(start) + n - 1 if n in swept else None)
        yield case(f'{name} {n}', file, start + H(*presses[:n]), sweep, **world)


def cases():
    # Ballista: breached; not yet on stage 30; the coordinates missing; all three trackers and each x answer.
    B = 'BallistaDialogue'
    yield from walk(B, 'stage 31', [1, 1], (1, 2), stage=31)
    yield from walk(B, 'stage 100', [1], (), stage=100)
    for s in (0, 25):
        yield from walk(B, f'stage {s}', [1], (), stage=s)
    yield from walk(B, 'no coordinates', [1, 1, 1, 1], (1, 2, 3), stage=30)
    yield from walk(B, 'two trackers', [1, 1, 1], (), stage=30, attrs={T1: True, T2: True})
    for x in (1, 2, 3, 4):
        for button in (1, 2, 3, 4, 5):
            yield from walk(B, f'x {x} button {button}', [1, button, 1], (1, 2) if button == x + 1 else (), stage=30,
                            attrs={T1: True, T2: True, T3: True, XCOORD: x})
    yield from walk(B, 'no x drawn', [1, 2, 1], (2,), stage=30, attrs={T1: True, T2: True, T3: True})
    yield case('unregistered', B, OPEN(B) + C(2), None, stage=30, registered=False)

    # Commander Montai.
    M = 'CommanderMontaiDialogue'
    yield from walk(M, 'stage 10 wood', [1] * 8 + [2, 1, 1], (9, 10), stage=10)
    yield from walk(M, 'stage 10 no', [1] * 8 + [3, 1], (9, 10), stage=10)
    yield from walk(M, 'stage 20 logs', [1, 1, 1, 1], (3, 4), stage=20, inventory={str(LOGS): 6})
    yield from walk(M, 'stage 20 five logs', [1, 1, 1, 1, 1], (), stage=20, inventory={str(LOGS): 5})
    yield from walk(M, 'stage 20 seven logs', [1, 1, 1, 1], (), stage=20, inventory={str(LOGS): 7})
    yield from walk(M, 'stage 25 try', [1] * 9 + [3, 1, 1, 1, 1], (12, 13, 14), stage=25)
    yield from walk(M, 'stage 25 no', [1] * 9 + [2, 1, 1], (10, 11), stage=25)
    yield from walk(M, 'stage 30', [1, 1, 1, 1], (), stage=30)
    yield from walk(M, 'stage 31 orb', [1, 1, 1, 1, 1], (4,), stage=31, inventory={str(ORB): 1})
    yield from walk(M, 'stage 31', [1, 1, 1, 1], (), stage=31)
    for s in (40, 100, 15):
        yield from walk(M, f'stage {s}', [1, 1, 1, 1], (), stage=s)
    yield case('stage 0', M, OPEN(M) + C(2), 0, stage=0)

    # Elkoy: by the orbs, the orb, the stage and his side of the maze.
    E = 'ElkoyDialogue'
    yield from walk(E, 'orbs exit stays', [1, 1, 1, 2, 1], (4,), at=EXIT_SIDE, stage=40, inventory={str(ORBS): 1})
    yield from walk(E, 'orbs exit out', [1, 1, 1, 3, 1, 1, 1, 1], (5, 6, 7), at=EXIT_SIDE, stage=40,
                    inventory={str(ORBS): 1})
    yield from walk(E, 'orbs village', [1, 1, 1, 1, 1, 1, 2, 1, 1, 1], (7, 8, 9), at=VILLAGE_SIDE, stage=40,
                    inventory={str(ORBS): 1})
    yield from walk(E, 'orbs village no', [1, 1, 1, 1, 1, 1, 3, 1, 1], (7, 8), at=VILLAGE_SIDE, stage=40,
                    inventory={str(ORBS): 1})
    yield from walk(E, 'orb village yes', [1, 1, 1, 1, 2, 1, 1, 1], (4, 5, 6, 7), at=VILLAGE_SIDE, stage=31,
                    inventory={str(ORB): 1})
    yield from walk(E, 'orb village no', [1, 1, 1, 1, 3, 1, 1], (6,), at=VILLAGE_SIDE, stage=31,
                    inventory={str(ORB): 1})
    yield from walk(E, 'orb exit', [1, 1, 1, 1, 1], (3, 4), at=EXIT_SIDE, stage=31, inventory={str(ORB): 1})
    yield from walk(E, 'orb and orbs', [1, 1, 1], (), at=EXIT_SIDE, stage=40, inventory={str(ORB): 1, str(ORBS): 1})
    for side, at in (('village', VILLAGE_SIDE), ('exit', EXIT_SIDE)):
        yield from walk(E, f'stage 100 {side} yes', [1, 1, 1, 1, 1, 2, 1, 1, 1], (6, 7, 8), at=at, stage=100)
        yield from walk(E, f'stage 100 {side} no', [1, 1, 1, 1, 1, 3, 1, 1], (7,), at=at, stage=100)
        yield from walk(E, f'stage 10 {side} yes', [1, 1, 1, 2, 1, 1, 1], (4, 5, 6), at=at, stage=10)
        yield from walk(E, f'stage 10 {side} no', [1, 1, 1, 3, 1, 1], (5,), at=at, stage=10)
        yield from walk(E, f'stage 40 {side} yes', [1, 1, 1, 2, 1, 1, 1], (4, 5, 6), at=at, stage=40)
        yield from walk(E, f'stage 40 {side} no', [1, 1, 1, 3, 1, 1], (5,), at=at, stage=40)
    yield from walk(E, 'stage 0', [1] * 9, (7, 8), at=EXIT_SIDE, stage=0)
    yield from walk(E, 'stage 39', [1, 1, 1], (), at=EXIT_SIDE, stage=39)
    for s in (41, 99):
        yield from walk(E, f'stage {s}', [1, 1], (), at=EXIT_SIDE, stage=s)
    yield case('the boundary row', E, OPEN(E, [2515, 3161, 0]) + C(3), None, stage=10)
    yield case('the row north', E, OPEN(E, [2515, 3162, 0]) + C(3), None, stage=10)

    # Khazard warlord.
    K = 'KhazardWarlordDialogue'
    yield from walk(K, 'stage 31', [1] * 5, (3, 4), stage=31)
    yield from walk(K, 'stage 40', [1] * 7, (5, 6), stage=40)
    for s in (30, 100):
        yield from walk(K, f'stage {s}', [1], (), stage=s)

    # King Bolren.
    KB = 'KingBolrenDialogue'
    yield from walk(KB, 'stage 0 leave', [1] * 5 + [2, 1, 1], (6, 7), stage=0)
    yield from walk(KB, 'stage 0 help', [1] * 5 + [3] + [1] * 8 + [2, 1, 1, 1, 1, 1, 1],
                    (15, 16, 17, 18, 19, 20, 21), stage=0)
    yield from walk(KB, 'stage 0 refuse', [1] * 5 + [3] + [1] * 8 + [3, 1, 1], (16, 17), stage=0)
    yield from walk(KB, 'stage 9', [1] * 5 + [3] + [1] * 8 + [2] + [1] * 5, (), stage=9)
    for s in (10, 30):
        yield from walk(KB, f'stage {s}', [1, 1, 1, 1], (), stage=s)
    yield from walk(KB, 'stage 31 orb help', [1] * 12 + [2] + [1] * 5, (13, 14, 15, 16, 17), stage=31,
                    inventory={str(ORB): 1})
    yield from walk(KB, 'stage 31 orb refuse', [1] * 12 + [3, 1, 1], (13, 14), stage=31, inventory={str(ORB): 1})
    yield from walk(KB, 'stage 31', [1] * 5, (), stage=31)
    yield from walk(KB, 'stage 40 orbs', [1] * 11, (8, 9, 10), stage=40, inventory={str(ORBS): 1})
    yield from walk(KB, 'stage 40', [1] * 5, (), stage=40)
    yield from walk(KB, 'stage 99', [1] * 7, (5, 6), stage=99, questRandom=[0], stackable=[995])
    yield from walk(KB, 'stage 100 amulet', [1, 1, 1], (2,), stage=100, inventory={str(AMULET): 1})
    yield from walk(KB, 'stage 100 amulet banked', [1, 1, 1], (), stage=100, bank={str(AMULET): 1})
    yield from walk(KB, 'stage 100 lost', [1, 1, 1, 1, 1], (3, 4), stage=100)
    yield from walk(KB, 'stage 100 lost, full', [1, 1, 1, 1], (), stage=100, freeSlots=0)
    for s in (50, 98):
        yield from walk(KB, f'stage {s}', [1], (), stage=s)
    yield case('stage 0 closed', KB, OPEN(KB) + C(3) + [{'op': 'close'}] + C(1), None, stage=0)

    # Lieutenant Schepbur and the local gnome: one walk each.
    yield from walk('LieutenantSchepburDialogue', 'talk', [1] * 8, (6, 7))
    yield from walk('LocalGnomeDialogue', 'talk', [1] * 3, (1, 2))

    # Remsai.
    R = 'RemsaiDialogue'
    yield from walk(R, 'orbs', [1, 1, 1], (1, 2), stage=40, inventory={str(ORBS): 1})
    yield from walk(R, 'orb', [1] * 5, (3, 4), stage=31, inventory={str(ORB): 1})
    for s in (0, 39):
        yield from walk(R, f'stage {s}', [1] * 5, (), stage=s)
    yield from walk(R, 'stage 40', [1] * 3, (2,), stage=40)
    yield from walk(R, 'stage 100', [1] * 3, (), stage=100)

    # The tracker gnomes.
    T = 'TrackerGnomeOneDialogue'
    yield from walk(T, 'stage 30', [1] * 7, (2, 3, 6), stage=30)
    yield from walk(T, 'stage 31 orb', [1, 1, 1], (), stage=31, inventory={str(ORB): 1})
    for s in (31, 40, 100, 20):
        yield from walk(T, f'stage {s}', [1, 1, 1], (), stage=s)
    T = 'TrackerGnomeTwoDialogue'
    yield from walk(T, 'stage 30', [1] * 11, (5, 6, 10), stage=30)
    yield from walk(T, 'stage 31 orb', [1, 1, 1], (), stage=31, inventory={str(ORB): 1})
    for s in (31, 40, 100, 20):
        yield from walk(T, f'stage {s}', [1, 1, 1], (), stage=s)
    T = 'TrackerGnomeThreeDialogue'
    for draw in (0, 1, 2, 3):
        yield from walk(T, f'stage 30 draw {draw}', [1] * 17, (10, 11, 16) if draw == 0 else (11,), stage=30,
                        kdraws=[draw])
    for x in (1, 2, 3, 4):
        yield from walk(T, f'stage 30 x {x}', [1] * 12, (11,), stage=30, attrs={XCOORD: x})
    yield from walk(T, 'stage 30 x 7', [1] * 12, (), stage=30, attrs={XCOORD: 7})
    for s in (31, 40, 100, 20):
        yield from walk(T, f'stage {s}', [1, 1, 1, 1], (), stage=s)
