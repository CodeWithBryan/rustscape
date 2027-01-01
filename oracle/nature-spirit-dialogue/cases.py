"""Cases for nature-spirit-dialogue: what the original NatureSpiritDialogue does, recorded by its generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, inventory, attrs) plus the quest kit's
`questClasses` (NatureSpiritQuest, registered through ClassScanner's QUEST branch) and `questStages`. Actions:
`register` (the dialogue), `openId` (Talk-to), `handle` (Continue; an option is its button). `sweep` is the index of an
action whose recorded calls each fail once in turn, or None.
"""

CLASS = 'content.region.morytania.quest.naturespirit.NatureSpiritDialogue'
QUEST = 'content.region.morytania.quest.naturespirit.NatureSpiritQuest'
NPC = 1051
INDEX = 95  # NatureSpiritQuest's index
SICKLE, SICKLE_B, POUCH = 2961, 2963, 2957

SCOPE = (
    'content/region/morytania/quest/naturespirit/NatureSpiritDialogue.kt (with NSTarlockDialogue.kt, NSDrezelDialogue.kt '
    'and NatureSpiritQuest.kt) compiled unchanged on JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28 over the listener kit '
    "with the quest kit overlay (oracle/quest-kit/stand-ins, NatureSpiritQuest registered through ClassScanner's QUEST "
    'branch) and the Nature Spirit stand-ins (oracle/nature-spirit-kit). Registration is ClassScanner\'s DIALOGUE branch; '
    'talking is DialogueInterpreter.open(id, npc). The cases cover every stage the plugin reads when it is made (60: the '
    'sickle asked for and stage 65, its four questions; 65 with and without the silver sickle, the blessing ending in '
    'the lock and the SickleBlessPulse submitted, not run; 70: the pouch given and stage 75; 75 with no, two and three '
    'ghasts killed, its five questions and the finish; any other stage the welcome), closing mid-way and Continues past '
    'the end, with failure sweeps. Not the pulse\'s ticks (the live world runs them), packet bytes or a live session.'
)

NEEDED_EVENTS = ['lock', 'submitPulse']

REGISTER = {'op': 'register', 'class': CLASS}
TALK = {'op': 'openId', 'key': NPC, 'npc': 0}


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
    out.setdefault('unstackable', [SICKLE, SICKLE_B, POUCH])
    out['questClasses'] = [QUEST] if registered else []
    out['questStages'] = {str(INDEX): stage}
    # Quest.finish's jingle draw, which the native host answers from the case (the oracle's draw is unseeded and
    # unrecorded).
    out['questRandom'] = [0]
    return out, sweep


def walk(name, actions, stage, swept=(), **world):
    """Each prefix of the actions after register and Talk-to; Talk-to swept, and each listed press (from 1)."""
    start = [REGISTER, TALK]
    for n in range(len(actions) + 1):
        sweep = 1 if n == 0 else (1 + n if n in swept else None)
        yield case(f'{name} {n}', start + actions[:n], sweep, stage=stage, **world)


def cases():
    yield case('registration', [REGISTER], 0)
    # Stage 60: the sickle asked for (stage 65 set), then each question and back to the menu.
    for o in (1, 2, 3):
        yield from walk(f'stage 60 question {o}', C(3) + [O(o)] + C(2), 60, (2, 3, 4, 5) if o == 1 else ())
    yield from walk('stage 60 thanks', C(3) + [O(4)] + C(1), 60, (4,))
    # Stage 65: with the sickle, the blessing; without it, back to the menu.
    yield from walk('stage 65 sickle', C(4), 65, (1, 2, 3, 4), inventory={str(SICKLE): 1})
    yield from walk('stage 65 blessed sickle only', C(3) + [O(4)], 65, (1,), inventory={str(SICKLE_B): 1})
    # Stage 70: the pouch.
    yield from walk('stage 70', C(4), 70, (1, 2, 3))
    # Stage 75: the ghasts.
    for killed in (0, 2):
        attrs = {} if killed == 0 else {'ns:ghasts_killed': killed}
        for o in (1, 2, 3, 4):
            yield from walk(f'stage 75 {killed} killed question {o}', C(2) + [O(o)] + C(2), 75,
                            (1, 2, 3, 4) if (killed, o) == (0, 1) else (), attrs=attrs)
        yield from walk(f'stage 75 {killed} killed thanks', C(2) + [O(5)] + C(1), 75, (), attrs=attrs)
    yield from walk('stage 75 three killed', C(3), 75, (1, 2, 3), attrs={'ns:ghasts_killed': 3})
    yield from walk('stage 75 four killed', C(3), 75, (), attrs={'ns:ghasts_killed': 4})
    for stage in (0, 55, 100):
        yield from walk(f'stage {stage}', C(2), stage, (1,) if stage == 100 else ())
    yield case('stage 60 closed', [REGISTER, TALK, H(), {'op': 'close'}] + C(2))
    yield case('stage 60 unregistered', [REGISTER, TALK] + C(3), None, stage=60, registered=False)
