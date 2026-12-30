"""Cases for almera-dialogue: what the original AlmeraDialogue (and the AlmeraDialogueFile it opens) does, recorded by
its generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, attrs, items, ...) plus the quest kit's
`questClasses` (WaterfallQuest, registered through ClassScanner's QUEST branch) and `questStages`, and its `actions`:
`define` (class), `interact` (type, id, option, node), and the dialogue kit's `handle` (Continue; an option is its
button). `sweep` is the index of an action whose recorded calls each fail once in turn, or None.
"""

CLASS = 'content.region.kandarin.quest.waterfall.AlmeraDialogue'
QUEST = 'content.region.kandarin.quest.waterfall.WaterfallQuest'
INDEX = 65  # WaterfallQuest's index
NPC_TYPE = 2  # IntType.NPC ordinal
ALMERA = 304

SCOPE = (
    'content/region/kandarin/quest/waterfall/AlmeraDialogue.kt compiled unchanged on JDK 11 with Kotlin 1.8.20 and '
    'ConstLib 1.4.28 over the listener kit with the quest kit overlay (oracle/quest-kit/stand-ins, WaterfallQuest '
    "registered through ClassScanner's QUEST branch, the quest's framework sources unchanged) and the Kandarin quest "
    'kit (oracle/kandarin-quests-kit). The cases cover the registration (twice, and talking before it), talk-to at '
    'every stage the first exec reads (0, 10, 20, 30, 100, and stages it names no label for), both answers of the '
    "stage-0 menu (the rush, and the help that starts the quest: startQuest's stage 10 and varp 65), the start with "
    'the quest unregistered and already started, closing mid-way and Continues past the end, with failure sweeps. Not '
    'packet bytes, real interfaces or definitions, or a live session.'
)

# Recorded call names the corpus must reach (the generator fails without them).
NEEDED_EVENTS = ['listen.add', 'setVarp']

DEFINE = {'op': 'define', 'class': CLASS}
TALK = [DEFINE, {'op': 'interact', 'type': NPC_TYPE, 'id': ALMERA, 'option': 'talk-to', 'node': ['npc', 0]}]


def H(*bs):
    return [{'op': 'handle', 'b': b} for b in bs]


def C(n=1):
    return H(*[1] * n)


def case(name, actions, sweep=None, stage=0, registered=True, **world):
    out = dict(name=name, actions=actions)
    out.setdefault('npcs', [ALMERA])
    out['questClasses'] = [QUEST] if registered else []
    out['questStages'] = {str(INDEX): stage}
    out.update(world)
    return out, sweep


S0 = TALK + C(2)  # "Hello.", her problem, then [rush, help]


def cases():
    yield case('registration', [DEFINE], 0)
    yield case('defined twice', [DEFINE, DEFINE])
    yield case('before registration', TALK[1:])
    yield case('talk', TALK, 1)
    yield case('stage 0 menu', S0 + C(1), len(S0))
    yield case('stage 0 rush', S0 + H(2) + C(2), len(S0))
    help_ = S0 + H(3)
    for n in range(4):
        yield case(f'stage 0 help {n}', help_ + C(n), len(help_) + n - 1 if n else len(S0))
    yield case('stage 0 help unregistered', help_ + C(3), None, registered=False)
    yield case('stage 0 closed', S0[:3] + [{'op': 'close'}] + C(2), None)
    yield case('stage 0 help closed', help_ + C(1) + [{'op': 'close'}] + C(2), None)
    for stage, n in [(10, 4), (20, 7), (30, 6), (100, 6)]:
        for k in range(n + 1):
            yield case(f'stage {stage} {k}', TALK + C(k), 1 if k == 0 else (len(TALK) + k - 1 if k == n else None),
                       stage=stage)
    for stage in [5, 11, 40, 99, 101, -1]:
        yield case(f'stage {stage}', TALK + C(1), None, stage=stage)
