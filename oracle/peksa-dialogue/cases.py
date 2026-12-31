"""Cases for peksa-dialogue: what the original PeksaDialogue and SCPeksaDialogue do, recorded by
oracle/peksa-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, `shop`) plus the quest kit's `questClasses`
(ScorpionCatcher, registered through ClassScanner's QUEST branch) and `questStages`. Actions: `register` (the dialogue),
`openId` (Talk-to), `openArgs` (a null NPC), `handle` (Continue; an option is its button). `sweep` is the index of an
action whose recorded calls each fail once in turn, or None.
"""

CLASS = 'content.region.misthalin.barbvillage.dialogue.PeksaDialogue'
QUEST = 'content.region.kandarin.quest.scorpioncatcher.ScorpionCatcher'
NPC = 538
INDEX = 108           # ScorpionCatcher's index

SCOPE = (
    'PeksaDialogue and SCPeksaDialogue with ScorpionCatcher, Quests, Quest, QuestRepository and Requirement.kt compiled '
    'unchanged on JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28 over the dialogue content kit with the quest kit overlay '
    "(oracle/quest-kit/stand-ins: ScorpionCatcher registered through ClassScanner's QUEST branch). Registration is "
    "ClassScanner's DIALOGUE branch; talking is DialogueInterpreter.open(id, npc). The cases cover the greeting and its "
    'topics at every Scorpion Catcher stage (the scorpion topic only at 30), the shop (opened or refused), passing, the '
    "scorpion file's lines, both of its topics and setQuestStage 40, Continues past the end, the quest unregistered and "
    'a null NPC, with failure sweeps. Not packet bytes, real interfaces or definitions, or a live session.'
)

NEEDED_EVENTS = ['openShop', 'setVarp']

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


def case(name, actions, sweep=None, stage=0, registered=True, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', [NPC])
    out.setdefault('questRandom', [0])
    out['questClasses'] = [QUEST] if registered else []
    out['questStages'] = {str(INDEX): stage}
    return out, sweep


def cases():
    yield case('greeting', START, 1)
    for stage in [0, 10, 20, 30, 40, 100]:
        yield case(f'stage {stage}: topics', START + C(1), 2, stage=stage)
        yield case(f'stage {stage}: shop', START + C(1) + [O(1), H()], 4, stage=stage)
        yield case(f'stage {stage}: pass', START + C(1) + [O(2)] + C(2), 3, stage=stage)
    yield case('the shop refused', START + C(1) + [O(1), H()], 4, shop=False)
    yield case('topics: an unlisted button', START + C(1) + [H(9)], 3, stage=30)
    ask = START + C(1) + [O(3)]
    yield case('stage 30: the scorpion topic', ask, 2, stage=30)
    for n in range(1, 6):
        yield case(f'stage 30: the file, {n} continues', ask + C(n), len(ask) + n - 1, stage=30)
    menu = ask + C(4)
    yield case('the outpost', menu + [O(1)], len(menu), stage=30)
    for n in range(1, 5):
        yield case(f'the outpost, {n} continues', menu + [O(1)] + C(n), len(menu) + n, stage=30)
    yield case('thanks', menu + [O(2)], len(menu), stage=30)
    for n in range(1, 4):
        yield case(f'thanks, {n} continues', menu + [O(2)] + C(n), len(menu) + n, stage=30)
    yield case('the file: an unlisted button', menu + [H(9)], len(menu), stage=30)
    yield case('the quest unregistered', START + C(1), 2, registered=False)
    yield case('the quest unregistered: shop', START + C(1) + [O(1), H()], 4, registered=False)
    yield case('a null NPC', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': [None]}], 1)
