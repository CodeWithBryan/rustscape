"""Cases for seer-dialogue: what the original SeerDialogue and SCSeerDialogue do, recorded by
oracle/seer-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, attrs) plus the quest kit's `questClasses`
(ScorpionCatcher, registered through ClassScanner's QUEST branch) and `questStages`. Actions: `register` (the
dialogue), `openId` (Talk-to), `openArgs` (a null NPC), `handle` (Continue; an option is its button). `sweep` is the
index of an action whose recorded calls each fail once in turn, or None.
"""

CLASS = 'content.region.kandarin.seers.dialogue.SeerDialogue'
QUEST = 'content.region.kandarin.quest.scorpioncatcher.ScorpionCatcher'
NPC = 388
INDEX = 108           # ScorpionCatcher's index
T = 'scorpion_catcher:caught_taverly'

SCOPE = (
    'SeerDialogue and SCSeerDialogue with ScorpionCatcher, Quests, Quest, QuestRepository and Requirement.kt compiled '
    'unchanged on JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28 over the dialogue content kit with the quest kit '
    "overlay (oracle/quest-kit/stand-ins: ScorpionCatcher registered through ClassScanner's QUEST branch), Scorpion "
    "Catcher's stand-ins (oracle/scorpion-catcher-kit) and an inert SeerDiaryDialogue (oracle/seer-dialogue/stand-ins: "
    "the diary talk is not ported). Registration is ClassScanner's DIALOGUE branch; talking is "
    'DialogueInterpreter.open(id, npc). The cases cover the greeting at every stage (the quest topics between 1 and 99, '
    'the other topics outside), both sayings, the diary topic, the quest topic at 10 (all three entries: the first '
    "scorpion's place and setQuestStage 20), at 20 with and without the first scorpion (the other two and "
    'setQuestStage 30), at 30 and 40, the quest unregistered and a null NPC, with failure sweeps. Not packet bytes, real '
    'interfaces or definitions, or a live session.'
)

NEEDED_EVENTS = ['setVarp', 'ContentAPI.getAttribute']

REGISTER = {'op': 'register', 'class': CLASS}
TALK = {'op': 'openId', 'key': NPC, 'npc': 0}
START = [REGISTER, TALK]


def H(b=1):
    return {'op': 'handle', 'b': b}


def O(n):
    """Option n of an options interface: its button n + 1 (the first line is the title)."""
    return H(n + 1)


def C(n):
    return [H(1)] * n


def case(name, actions, sweep=None, stage=0, registered=True, attrs=None, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', [NPC])
    out.setdefault('questRandom', [0])
    out['questClasses'] = [QUEST] if registered else []
    out['questStages'] = {str(INDEX): stage}
    if attrs:
        out['attrs'] = attrs
    return out, sweep


def walk(name, actions, depth, swept=(), **kw):
    """`actions`, then Continue up to `depth` times: one case per prefix; those whose Continue count is in `swept`
    sweep their last action."""
    for n in range(depth + 1):
        path = actions + C(n)
        yield case(f'{name}: {n} continues', path, len(path) - 1 if n in swept else None, **kw)


def cases():
    menu = START + C(2)
    for stage in [0, 1, 10, 20, 30, 40, 99, 100]:
        yield from walk(f'stage {stage}', START, 2, (0, 1, 2), stage=stage)
        yield from walk(f'stage {stage}: diary', menu + [O(2)], 2, (0, 1), stage=stage)
    for stage in [0, 100]:
        yield from walk(f'stage {stage}: something else', menu + [O(1)], 1, (0, 1), stage=stage)
        yield from walk(f'stage {stage}: greetings', menu + [O(1), O(1)], 2, (0, 1), stage=stage)
        yield from walk(f'stage {stage}: power', menu + [O(1), O(2)], 2, (0, 1), stage=stage)
    quest = menu + [O(1)]
    yield from walk('stage 10: the quest', quest, 0, (0,), stage=10)
    yield from walk('stage 10: locate', quest + [O(1)], 13, tuple(range(14)), stage=10)
    yield from walk('stage 10: thormac', quest + [O(2)], 13, tuple(range(14)), stage=10)
    yield from walk('stage 10: power', quest + [O(3)], 2, (0, 1), stage=10)
    yield case('stage 10: an unlisted button', quest + [H(9)], len(quest), stage=10)
    yield from walk('stage 20: not caught', quest, 1, (0, 1), stage=20)
    yield from walk('stage 20: caught', quest, 8, tuple(range(9)), stage=20, attrs={T: True})
    yield from walk('stage 30: caught', quest, 1, (0, 1), stage=30, attrs={T: True})
    yield from walk('stage 40', quest, 1, (0,), stage=40)
    yield case('stage 20: the attribute an Integer', quest, len(quest) - 1, stage=20, attrs={T: 1})
    yield from walk('the quest unregistered', START, 2, (0, 1), registered=False)
    yield case('a null NPC', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': [None]}], 1)
