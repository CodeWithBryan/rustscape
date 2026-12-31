"""Cases for thormac-dialogue: what the original ThormacDialogue and SCThormacDialogue do, recorded by
oracle/thormac-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, inventory, attrs, freeSlots) plus the quest
kit's `questClasses` (ScorpionCatcher, registered through ClassScanner's QUEST branch) and `questStages`. Actions:
`register` (the dialogue), `openId` (Talk-to), `openArgs` (a null NPC), `handle` (Continue; an option is its button).
`sweep` is the index of an action whose recorded calls each fail once in turn, or None.
"""

CLASS = 'content.region.kandarin.dialogue.ThormacDialogue'
QUEST = 'content.region.kandarin.quest.scorpioncatcher.ScorpionCatcher'
NPC = 389
INDEX = 108           # ScorpionCatcher's index
EMPTY, FULL = 456, 463
T, B, M = 'scorpion_catcher:caught_taverly', 'scorpion_catcher:caught_barb', 'scorpion_catcher:caught_monk'

SCOPE = (
    'ThormacDialogue and SCThormacDialogue with ScorpionCatcher, Quests, Quest, QuestRepository and Requirement.kt '
    'compiled unchanged on JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28 over the dialogue content kit with the quest '
    "kit overlay (oracle/quest-kit/stand-ins: ScorpionCatcher registered through ClassScanner's QUEST branch) and "
    "Scorpion Catcher's stand-ins (oracle/scorpion-catcher-kit: Skills.getStaticLevels, InterfaceManager.openComponent). "
    "Registration is ClassScanner's DIALOGUE branch; talking is DialogueInterpreter.open(id, npc). The cases cover the "
    'offer at stage 0 (busy, every topic, the reward talk before and after the start, the cage given with startQuest, '
    'a full inventory), stages 10 to 40 (a partial cage held, each of the seven, none: another cage and the attributes '
    'removed), the full cage at any stage (taken back, the attributes removed, finishQuest), the quest complete (the '
    'thanks, both topics, the enchanting interface), the quest unregistered and a null NPC, with failure sweeps. Not '
    'packet bytes, real interfaces or definitions, or a live session.'
)

NEEDED_EVENTS = ['openComponent', 'ContentAPI.hasAnItem', 'ContentAPI.hasSpaceFor', 'ContentAPI.addItemOrDrop',
                 'setVarp']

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
    out.setdefault('questRandom', [0])  # finish's jingle draw (unrecorded by the oracle)
    out.setdefault('unstackable', list(range(456, 464)))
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
    yield from walk('stage 0', START, 1, (0, 1))
    yield from walk('stage 0 busy', START + C(1) + [O(2)], 2, (0, 1))
    menu = START + C(1) + [O(1)] + C(4)
    yield from walk('stage 0 assistance', START + C(1) + [O(1)], 4, (1, 3, 4))
    yield case('stage 0 menu: an unlisted button', menu + [H(9)], len(menu))
    yield from walk('stage 0 not interested', menu + [O(3)], 2, (0, 1))
    yield from walk('stage 0 reward', menu + [O(2)], 3, (1, 2, 3))
    yield from walk('stage 0 reward: not interested', menu + [O(2)] + C(2) + [O(2)], 2, (0,))
    catch = menu + [O(1)]
    yield from walk('stage 0 catch', catch, 6, (1, 2, 3, 4, 5))
    yield from walk('stage 0 catch: full inventory', catch, 3, (1, 2, 3), freeSlots=0)
    after = catch + C(4)
    yield from walk('stage 0 catch: reward after the start', after + [O(1)], 3, (1, 2))
    yield from walk('stage 0 catch: will do', after + [O(2)], 2, (0, 1))
    yield from walk('stage 0 reward then catch', menu + [O(2)] + C(2) + [O(1)], 4, (2, 3))
    for stage in [10, 20, 30, 40, 1, 99]:
        yield from walk(f'stage {stage}: no cage', START, 3, (0, 1, 2), stage=stage, attrs={T: True, B: True})
        yield from walk(f'stage {stage}: empty cage', START, 3, (1, 2), stage=stage, inventory={str(EMPTY): 1})
        yield from walk(f'stage {stage}: all three', START, 4, (1, 2, 3), stage=stage, inventory={str(FULL): 1},
                        attrs={T: True, B: True, M: True})
    for cage in range(457, 463):
        yield case(f'stage 30: cage {cage}', START + C(2), 2, stage=30, inventory={str(cage): 1})
    yield case('stage 30: both cages', START + C(1), 1, stage=30, inventory={str(FULL): 1, str(EMPTY): 1})
    yield from walk('complete', START, 1, (0, 1), stage=100)
    yield from walk('complete: okay', START + C(1) + [O(1)], 2, (0,), stage=100)
    yield from walk('complete: enchant', START + C(1) + [O(2)], 3, (1, 2, 3), stage=100)
    yield case('complete: an unlisted button', START + C(1) + [H(9)], 2, stage=100)
    yield from walk('the quest unregistered', START, 2, (0, 1), registered=False)
    yield case('a null NPC', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': [None]}], 1)
