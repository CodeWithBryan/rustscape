"""Cases for trobert-dialogue: what the original TrobertDialogue (and the TrobertDialogueFile it opens) does, recorded by
oracle/trobert-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, `attrs`, `inventory`, ...) plus the quest
kit's `questClasses` (HeroesQuest), `questDefinitions` (the quests its requirements read) and `questStages`.
Actions: `register` (the dialogue), `openId` (Talk-to), `openArgs`, `handle` (Continue; an option is its button).
"""

NEEDED_EVENTS = ['ContentAPI.addItemOrDrop']

CLASS = 'content.region.asgarnia.burthorpe.quest.heroesquest.TrobertDialogue'
QUEST = 'content.region.asgarnia.burthorpe.quest.heroesquest.HeroesQuest'
BASE = [['SHIELD_OF_ARRAV', 29, 28, 1, 145, 0, 1, 7], ['LOST_CITY', 83, 82, 3, 147, 0, 1, 6],
        ['MERLINS_CRYSTAL', 87, 86, 6, 14, 0, 1, 7], ['DRAGON_SLAYER', 18, 17, 2, 176, 0, 1, 10]]
NPC = 1884
INDEX = 75            # HeroesQuest's index
B = '/save:quest:heroesquest-'
PG, BG = 'phoenix-gang', 'black-arm-gang'
UNSTACKABLE = [1584]

REGISTER = {'op': 'register', 'class': CLASS}
TALK = {'op': 'openId', 'key': NPC, 'npc': 0}
START = [REGISTER, TALK]


def H(b):
    return {'op': 'handle', 'b': b}


def O(n):
    """Option n (from 1) of an options interface: its button n + 1 (the first line is the title)."""
    return H(n + 1)


def C(n):
    return [H(1)] * n


def case(name, actions, sweep=None, stage=0, registered=True, attrs=None, others=None, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', [NPC])
    out.setdefault('unstackable', UNSTACKABLE)
    out.setdefault('stackable', [])
    out.setdefault('questRandom', [0])
    out['questClasses'] = [QUEST] if registered else []
    out['questDefinitions'] = BASE
    stages = {str(INDEX): stage}
    stages.update({str(k): v for k, v in (others or {}).items()})
    out['questStages'] = stages
    if attrs:
        out['attrs'] = attrs
    return out, sweep


def walk(name, actions, depth, swept=(), **kw):
    """`actions`, then Continue up to `depth` times: one case per prefix (the last a Continue past the end); the
    prefixes whose Continue count is in `swept` sweep their last action."""
    for n in range(depth + 1):
        path = actions + C(n)
        yield case(f'{name}: {n} continues', path, len(path) - 1 if n in swept else None, **kw)


def cases():
    for s in (0, 1):
        yield from walk(f'stage {s}', START, 3, (0, 1, 2, 3) if s == 0 else (), stage=s)
    yield from walk('stage 2', START, 1, (0, 1), stage=2)
    menu = START + C(1)
    yield from walk('stage 2: candlesticks', menu + [O(1)], 4, (0, 1, 3, 4), stage=2)
    yield from walk('stage 2: pleased', menu + [O(2)], 6, (0, 1, 2, 6), stage=2)
    yield case('stage 2: an unlisted option', menu + [H(9)], 2, stage=2)
    offer = menu + [O(1)] + C(4)
    yield from walk('stage 2: volunteer', offer + [O(1)], 2, (0, 1, 2), stage=2)
    yield case('stage 2: volunteer, full', offer + [O(1)] + C(1), 5 + 1, stage=2, room=0)
    yield case('stage 2: volunteer at 3', offer + [O(1)] + C(1), None, stage=3)
    yield from walk('stage 2: good luck', offer + [O(2)], 2, (0, 2), stage=2)
    yield case('stage 2: an unlisted second option', offer + [H(9)], len(offer), stage=2)
    for s in (3, 4, 5):
        sw = (0, 1, 2) if s == 3 else ()
        yield from walk(f'stage {s}: papers', START, 2, sw, stage=s, inventory={'1584': 1})
        yield from walk(f'stage {s}: no papers', START, 2, sw, stage=s)
    for s in (6, 100):
        yield from walk(f'stage {s}', START, 3, (0, 3) if s == 6 else (), stage=s)
    for s in (7, -1):
        yield case(f'stage {s}: no clause', START + C(1), 1, stage=s)
    yield case('unregistered', START + C(1), 1, registered=False)
