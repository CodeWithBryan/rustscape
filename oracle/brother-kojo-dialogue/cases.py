"""Cases for brother-kojo-dialogue: what the original BrotherKojoDialogue (and the BrotherKojoDialogueFile it opens)
does, recorded by oracle/brother-kojo-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, `attrs`, `inventory`, ...) plus the quest
kit's `questClasses` (ClockTower) and `questStages`. Actions: `register` (the dialogue), `openId` (Talk-to),
`handle` (Continue; an option is its button).
"""

CLASS = 'content.region.kandarin.ardougne.dialogue.BrotherKojoDialogue'
QUEST = 'content.region.kandarin.ardougne.quest.clocktower.ClockTower'
NPC = 223
INDEX = 38            # ClockTower's index
RATS = 'quest:clocktower-askkojoaboutrats'
POISONED = '/save:quest:clocktower-poisonplaced'

SCOPE = (
    'content/region/kandarin/ardougne/dialogue/BrotherKojoDialogue.kt and quest/clocktower/BrotherKojoDialogueFile.kt '
    'compiled unchanged on JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28 over the listener content kit with the quest '
    "kit overlay (oracle/quest-kit/stand-ins, ClockTower registered through ClassScanner's QUEST branch) and the "
    "Kandarin quest kit (oracle/kandarin-quests-kit). Registration is ClassScanner's DIALOGUE branch; talking is "
    'DialogueInterpreter.open(id, npc). The cases cover every quest stage (0 with each topic, the reward talk and the '
    'loop back; 1 with the hints; 2, 3, 4; 5 and 10 finishing the quest; 100; 11 and 99 saying nothing), the rats '
    'branch (asked about the rats, not yet poisoned; poisoned), a female player, an unregistered quest, Continues '
    'past the end, with failure sweeps. Not packet bytes, real interfaces or definitions, or a live session.'
)

NEEDED_EVENTS = ['ContentAPI.getAttribute']

REGISTER = {'op': 'register', 'class': CLASS}
TALK = {'op': 'openId', 'key': NPC, 'npc': 0}
START = [REGISTER, TALK]


def H(b=1):
    return {'op': 'handle', 'b': b}


def O(n):
    """Option n (from 1) of an options interface: its button n + 1 (the first line is the title)."""
    return H(n + 1)


def C(n):
    return [H(1)] * n


def case(name, actions, sweep=None, stage=0, registered=True, attrs=None, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', [NPC])
    out.setdefault('questRandom', [0])  # finish's jingle draw (unrecorded by the oracle)
    out.setdefault('stackable', [995])
    out['questClasses'] = [QUEST] if registered else []
    out['questStages'] = {str(INDEX): stage}
    if attrs:
        out['attrs'] = attrs
    return out, sweep


def walk(name, actions, depth, swept=(), **kw):
    """`actions`, then Continue up to `depth` times: one case per prefix; the prefixes whose Continue count is in
    `swept` sweep their last action."""
    for n in range(depth + 1):
        path = actions + C(n)
        yield case(f'{name}: {n} continues', path, len(path) - 1 if n in swept else None, **kw)


def cases():
    menu = START + C(4)
    yield from walk('stage 0', START, 4, (0, 4))
    yield from walk('stage 0 help', menu + [O(1)], 5, (0, 4, 5))
    yield from walk('stage 0 reward', menu + [O(2)], 3, (1, 2))
    yield from walk('stage 0 not now', menu + [O(3)], 2, (1,))
    yield case('stage 0 help, a female player', menu + [O(1)] + C(1), 1 + len(menu), male=False)
    yield case('stage 0 menu: an unlisted button', menu + [H(9)], len(menu))
    yield case('stage 0 unregistered quest', START + C(2), None, registered=False)
    hints = START + C(1)
    yield from walk('stage 1', START, 1, (0, 1), stage=1)
    yield from walk('stage 1 carry on', hints + [O(2)], 1, (0,), stage=1)
    for k in range(1, 5):
        yield from walk(f'stage 1 hint {k}', hints + [O(1), O(k)], 2, (1, 2) if k == 3 else (), stage=1)
    for s, depth in ((2, 2), (3, 2), (4, 1)):
        yield from walk(f'stage {s}', START, depth, (0, 1), stage=s)
    for s in (5, 10):
        yield from walk(f'stage {s}', START, 4, (3,) if s == 5 else (), stage=s)
    yield case('stage 7 finish, a full inventory', START + C(3), 3, stage=7,
               inventory={str(i): 1 for i in range(1000, 1028)}, unstackable=list(range(1000, 1028)))
    yield from walk('stage 100', START, 1, (0,), stage=100)
    for s in (11, 99, -1):
        yield case(f'stage {s}', START + C(1), 1 if s == 11 else None, stage=s)
    yield from walk('rats', START, 5, (0, 4, 5), stage=3, attrs={RATS: True})
    yield from walk('rats poisoned', START, 2, (0,), stage=3, attrs={RATS: True, POISONED: True})
    yield case('poisoned, not asked', START + C(1), None, stage=3, attrs={POISONED: True})
    yield case('rats at stage 0', START + C(2), 2, stage=0, attrs={RATS: True})
