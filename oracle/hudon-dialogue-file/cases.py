"""Cases for hudon-dialogue-file: what the original HudonDialogueFile does when WaterfallListeners' talk-to opens it
(`DialogueLabeller.open(player, HudonDialogueFile(), node as NPC)`), recorded by its generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, ...) plus the quest kit's `questClasses`
(WaterfallQuest) and `questStages`, and its `actions`: the listener kit's `openFile` (the file built by reflection and
opened through DialogueLabeller.open with the NPC), the dialogue kit's `handle` (Continue) and `close`. `sweep` is the
index of an action whose recorded calls each fail once in turn, or None.
"""

FILE = 'content.region.kandarin.quest.waterfall.HudonDialogueFile'
QUEST = 'content.region.kandarin.quest.waterfall.WaterfallQuest'
INDEX = 65
HUDON = 305

SCOPE = (
    'content/region/kandarin/quest/waterfall/HudonDialogueFile.kt compiled unchanged on JDK 11 with Kotlin 1.8.20 and '
    'ConstLib 1.4.28 over the listener kit with the quest kit overlay (oracle/quest-kit/stand-ins, WaterfallQuest '
    "registered through ClassScanner's QUEST branch) and the Kandarin quest kit (oracle/kandarin-quests-kit); the file "
    "is opened as WaterfallListeners' talk-to opens it (DialogueLabeller.open with Hudon), through the listener kit's "
    'openFile. The cases cover every stage label (10, with the stage set to 20 and varp 65; 20; 30; 100) walked page by '
    'page, the stages it names no label for, the quest unregistered, closing mid-way and Continues past the end, with '
    'failure sweeps. Not WaterfallListeners itself (a live-only binding), packet bytes or a live session.'
)

# Recorded call names the corpus must reach (the generator fails without them).
NEEDED_EVENTS = ['setVarp']

OPEN = [{'op': 'openFile', 'class': FILE, 'args': [], 'labeller': True, 'npc': 0}]


def C(n=1):
    return [{'op': 'handle', 'b': 1}] * n


def case(name, actions, sweep=None, stage=10, registered=True, **world):
    out = dict(name=name, actions=actions)
    out.setdefault('npcs', [HUDON])
    out['questClasses'] = [QUEST] if registered else []
    out['questStages'] = {str(INDEX): stage}
    out.update(world)
    return out, sweep


def cases():
    for stage, n in [(10, 8), (20, 2), (30, 9), (100, 4)]:
        for k in range(n + 1):
            yield case(f'stage {stage} {k}', OPEN + C(k), 0 if k == 0 else (k if k in (n - 1, n) else None),
                       stage=stage)
    yield case('stage 10 unregistered', OPEN + C(8), None, registered=False)
    yield case('stage 10 closed', OPEN + C(3) + [{'op': 'close'}] + C(1), None)
    yield case('stage 10 closed after the stage', OPEN + C(7) + [{'op': 'close'}], 8)
    for stage in [0, 5, 15, 25, 99, 101]:
        yield case(f'stage {stage}', OPEN + C(1), None, stage=stage)
