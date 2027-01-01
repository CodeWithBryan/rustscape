"""Cases for nature-spirit-files: what the original Nature Spirit dialogue files do when they are opened
(`openDialogue(player, File(), npc)`; the journal's without an NPC), recorded by its generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, inventory) plus the quest kit's `questClasses`
(NatureSpiritQuest) and `questStages`, and its `actions`: the listener kit's `openFile` (the file built by reflection
and opened with openDialogue), the dialogue kit's `handle` (Continue; an option is its button) and `close`. `sweep` is
the index of an action whose recorded calls each fail once in turn, or None.
"""

PKG = 'content.region.morytania.quest.naturespirit.'
QUEST = PKG + 'NatureSpiritQuest'
INDEX = 95  # NatureSpiritQuest's index
NPC = {'NSDrezelDialogue': 7707, 'NSJournalDialogue': None, 'FillimanCompletionDialogue': 1050}
MEAT_PIE, APPLE_PIE = 2327, 2323

SCOPE = (
    'content/region/morytania/quest/naturespirit/NSDrezelDialogue.kt and NSListeners.kt\'s NSJournalDialogue and '
    'FillimanCompletionDialogue (with CompleteSpellPulse; the NSListeners class left out), with NatureSpiritDialogue.kt, '
    'NSTarlockDialogue.kt and NatureSpiritQuest.kt, compiled unchanged on JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28 '
    "over the listener kit with the quest kit overlay (oracle/quest-kit/stand-ins, NatureSpiritQuest registered through "
    "ClassScanner's QUEST branch) and the Nature Spirit stand-ins (oracle/nature-spirit-kit); each file is opened "
    'through the listener kit\'s openFile (openDialogue with its NPC; the journal\'s without one). The cases walk '
    "Drezel's every quest-stage branch (0 and 5: the request with each option, the food given and the quest started; "
    '15; 35: the blessing ending in the lock and BlessingPulse run in the player\'s PulseManager, not ticked; 40: stage '
    "45; any other stage), the journal's two pages and Filliman's completion ending in the lock and CompleteSpellPulse "
    'submitted, not run; closing mid-way and Continues past the end, with failure sweeps. Not the pulses\' ticks (the '
    'live world runs them), NSListeners\' listeners (a live-only binding), packet bytes or a live session.'
)

NEEDED_EVENTS = ['lock', 'lockAll', 'submitPulse', 'pulseRun']


def OPEN(file):
    a = {'op': 'openFile', 'class': PKG + file, 'args': [], 'labeller': False}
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


def case(name, file, actions, sweep=None, stage=0, registered=True, **world):
    out = dict(name=f'{file} {name}', actions=actions)
    out['npcs'] = [] if NPC[file] is None else [NPC[file]]
    out.setdefault('unstackable', [MEAT_PIE, APPLE_PIE])
    out.setdefault('stackable', [])
    out['questClasses'] = [QUEST] if registered else []
    out['questStages'] = {str(INDEX): stage}
    out.update(world)
    return out, sweep


def walk(file, name, presses, stage, swept=(), **world):
    """Each prefix of `presses` (the actions after the open), the open swept on the empty prefix and each index of
    `swept` (a press number from 1) on its prefix."""
    start = OPEN(file)
    for n in range(len(presses) + 1):
        sweep = 0 if n == 0 else (n if n in swept else None)
        yield case(f'{name} {n}', file, start + presses[:n], sweep, stage=stage, **world)


def cases():
    d = 'NSDrezelDialogue'
    # Stages 0 and 5: the request. The open is the file's first handle (stage 0: the options).
    for stage in (0, 5):
        yield from walk(d, f'stage {stage} not interested', O(1) + C(1), stage, (1,) if stage == 0 else ())
        accept = O(2) + C(2) + O(4) + C(2) + O(1) + C(5)
        yield from walk(d, f'stage {stage} accept', accept, stage, tuple(range(1, 14)) if stage == 0
                        else (10, 11, 12, 13))
        for o in (1, 2, 3):
            yield from walk(d, f'stage {stage} question {o}', O(2) + C(2) + O(o) + C(2), stage,
                            (4, 5, 6) if stage == 0 else ())
        yield from walk(d, f'stage {stage} cannot help', O(2) + C(2) + O(5) + C(1), stage, (4,) if stage == 0 else ())
        yield from walk(d, f'stage {stage} not sure', O(2) + C(2) + O(4) + C(2) + O(2) + C(1), stage,
                        (7,) if stage == 0 else ())
    yield from walk(d, 'stage 15', C(5), 15, (1, 2, 3, 4, 5))
    yield from walk(d, 'stage 35', C(5), 35, (1, 2, 3, 4, 5))
    yield from walk(d, 'stage 40', C(2), 40, (1, 2))
    for stage in (10, 45, 100):
        yield from walk(d, f'stage {stage}', C(3), stage, (1, 2, 3) if stage == 45 else ())
    yield case('stage 0 closed', d, OPEN(d) + O(2) + [{'op': 'close'}] + C(2))
    yield case('stage 0 unregistered', d, OPEN(d) + O(2) + C(2), None, registered=False)
    j = 'NSJournalDialogue'
    yield from walk(j, 'read', C(3), 0, (1, 2, 3))
    yield from walk(j, 'read stage 30', C(2), 30)
    f = 'FillimanCompletionDialogue'
    yield from walk(f, 'completion', C(3), 55, (1, 2, 3))
    yield from walk(f, 'completion stage 0', C(3), 0)
    yield case('completion closed', f, OPEN(f) + [{'op': 'close'}] + C(2), None, stage=55)
