"""Cases for nstarlock-dialogue: what the original NSTarlockDialogue (Filliman Tarlock's spirit, 1050) does, recorded by
its generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, inventory, bankItems, equipSlots/worn, attrs)
plus the player's tile (`at`: the faith stone or beside it) and the quest kit's `questClasses` (NatureSpiritQuest, registered through ClassScanner's QUEST branch) and
`questStages`. Actions: `register` (the dialogue), `openId` (Talk-to), `handle` (Continue; an option is its button). `sweep` is the index of an action whose recorded calls
each fail once in turn, or None.
"""

CLASS = 'content.region.morytania.quest.naturespirit.NSTarlockDialogue'
QUEST = 'content.region.morytania.quest.naturespirit.NatureSpiritQuest'
NPC = 1050
INDEX = 95  # NatureSpiritQuest's index
GHOSTSPEAK, MIRROR, JOURNAL, SPELL, USED, FUNGUS = 552, 2966, 2967, 2968, 2969, 2970
STONE = [3440, 3335, 0]
OFF = [3441, 3337, 0]

SCOPE = (
    'content/region/morytania/quest/naturespirit/NSTarlockDialogue.kt (with NatureSpiritDialogue.kt, NSDrezelDialogue.kt '
    'and NatureSpiritQuest.kt) compiled unchanged on JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28 over the listener kit '
    "with the quest kit overlay (oracle/quest-kit/stand-ins, NatureSpiritQuest registered through ClassScanner's QUEST "
    "branch) and the Nature Spirit stand-ins (oracle/nature-spirit-kit). Registration is ClassScanner's DIALOGUE branch; "
    'talking is DialogueInterpreter.open(id, npc). The cases cover every stage the open reads (the ghost speak check and '
    'stage 15; 10 and 15: the first meeting with and without the amulet and its four options; 20 with and without the '
    "mirror; 25 with and without the journal; 30: the five options and the spell given (35); 35 with the spell held, "
    'banked or lost; 45 with and without the fungus and the spell; 50: the five options, the puzzle with each of the '
    "card, the fungus and the stone missing and solved (the lock, three projectiles and the Pulse(4) run in the "
    "player's PulseManager, not ticked), the bloom scroll asked for with and without one; any other stage), closing "
    'mid-way and Continues past the end, with failure sweeps. Not the pulse\'s run (the live world runs it), packet '
    'bytes or a live session.'
)

NEEDED_EVENTS = ['lockAll', 'spawnProjectileAt', 'pulseRun']

REGISTER = {'op': 'register', 'class': CLASS}
TALK = {'op': 'openId', 'key': NPC, 'npc': 0}
WORN = dict(equipSlots={str(GHOSTSPEAK): 2}, worn={'2': [GHOSTSPEAK, 1]})
UNWORN = dict(equipSlots={str(GHOSTSPEAK): 2}, worn={})


def H(b=1):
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
    out.setdefault('unstackable', [GHOSTSPEAK, MIRROR, JOURNAL, SPELL, USED, FUNGUS])
    out.setdefault('equipSlots', WORN['equipSlots'])
    out.setdefault('worn', WORN['worn'])
    out['questClasses'] = [QUEST] if registered else []
    out['questStages'] = {str(INDEX): stage}
    return out, sweep


def walk(name, actions, stage, swept=(), at=None, **world):
    """Each prefix of the actions after register and Talk-to; Talk-to swept, and each listed press (from 1)."""
    start = [REGISTER, TALK]
    t = 1
    if at is not None:
        world['at'] = at
    for n in range(len(actions) + 1):
        sweep = t if n == 0 else (t + n if n in swept else None)
        yield case(f'{name} {n}', start + actions[:n], sweep, stage=stage, **world)


def cases():
    yield case('registration', [REGISTER], 0)
    # The ghost speak check (stage over 10 without the amulet).
    for stage in (15, 30, 50):
        yield from walk(f'stage {stage} no amulet', C(1), stage, (), **UNWORN)
    # Stages 10 and 15: the first meeting.
    for stage in (10, 15):
        yield from walk(f'stage {stage} hello no amulet', C(4), stage, (1, 2) if stage == 10 else (), **UNWORN)
        for o in (1, 2, 3):
            n = {1: 7, 2: 3, 3: 3}[o]
            yield from walk(f'stage {stage} hello option {o}', C(3) + [O(o)] + C(n) + [O(4)], stage,
                            (3, 4, 5) if stage == 10 else ())
        yield from walk(f'stage {stage} hello thanks', C(3) + [O(4)] + C(1), stage, (4,) if stage == 10 else ())
    # Stage 20: the mirror.
    yield from walk('stage 20 mirror', C(9), 20, (1, 2, 3, 4, 5, 6, 7, 8, 9), inventory={str(MIRROR): 1})
    yield from walk('stage 20 journal', C(12), 20, (8, 9), inventory={str(MIRROR): 1, str(JOURNAL): 1})
    yield from walk('stage 20 no mirror', C(1) + [O(4)], 20, (1,))
    # Stage 25: the journal.
    yield from walk('stage 25 no journal', C(2), 25, (1, 2))
    yield from walk('stage 25 journal', C(6) + [O(4)] + C(9), 25, tuple(range(1, 17)), inventory={str(JOURNAL): 1})
    # Stage 30: the options.
    for o in (1, 2, 3):
        yield from walk(f'stage 30 option {o}', C(1) + [O(o)] + C(2), 30, (2, 3) if o == 1 else ())
    yield from walk('stage 30 thanks', C(1) + [O(5)] + C(1), 30, (2,))
    # Stage 35: the blessing and the bloom scroll.
    yield from walk('stage 35 spell held', C(4), 35, (1, 2, 3), inventory={str(SPELL): 1})
    yield from walk('stage 35 spell banked', C(4), 35, (3,), bankItems={str(SPELL): 1})
    yield from walk('stage 35 spell lost', C(6), 35, (3, 4, 5))
    # Stage 45: blessed, the fungus.
    yield from walk('stage 45 no fungus spell held', C(5), 45, (1, 2, 3, 4), inventory={str(SPELL): 1})
    yield from walk('stage 45 no fungus spell banked', C(5), 45, (4,), bankItems={str(SPELL): 1})
    yield from walk('stage 45 no fungus spell lost', C(7), 45, (4, 5, 6))
    yield from walk('stage 45 fungus', C(4) + [O(5)] + C(1), 45, (1, 2, 3, 4), inventory={str(FUNGUS): 1})
    # Stage 50: the spell's components.
    yield from walk('stage 50 option 1', C(1) + [O(1)] + C(5), 50, (1, 2, 3, 4, 5, 6))
    yield from walk('stage 50 option 2', C(1) + [O(2)] + C(3), 50, (2, 3, 4))
    yield from walk('stage 50 thanks', C(1) + [O(5)] + C(1), 50, (2,))
    placed = {'ns:fungus_placed': True, 'ns:card_placed': True}
    for missing in ('ns:fungus_placed', 'ns:card_placed', None):
        attrs = {k: v for k, v in placed.items() if k != missing}
        yield from walk(f'stage 50 puzzle without {missing}', C(1) + [O(3)] + C(4), 50, (2, 3, 4), at=STONE,
                        attrs=attrs)
    yield from walk('stage 50 puzzle off the stone', C(1) + [O(3)] + C(4), 50, (4,), at=OFF, attrs=placed)
    yield from walk('stage 50 bloom scroll held', C(1) + [O(4)] + C(2), 50, (2, 3), inventory={str(SPELL): 1})
    yield from walk('stage 50 bloom scroll banked', C(1) + [O(4)] + C(2), 50, (3,), bankItems={str(SPELL): 1})
    yield from walk('stage 50 bloom scroll lost', C(1) + [O(4)] + C(2), 50, (3,))
    for stage in (0, 5, 55, 100):
        yield from walk(f'stage {stage}', C(2), stage, (1,) if stage == 55 else ())
    yield case('stage 20 closed', [REGISTER, TALK, H(), {'op': 'close'}] + C(2), stage=20)
    yield case('stage 20 unregistered', [REGISTER, TALK] + C(3), None, stage=20, registered=False)
