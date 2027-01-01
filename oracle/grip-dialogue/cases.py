"""Cases for grip-dialogue: what the original GripDialogue (and the GripDialogueFile it opens) does, recorded by
oracle/grip-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, `attrs`, `inventory`, ...) plus the quest
kit's `questClasses` (HeroesQuest), `questDefinitions` (the quests its requirements read) and `questStages`.
Actions: `register` (the dialogue), `openId` (Talk-to), `openArgs`, `handle` (Continue; an option is its button).
"""

NEEDED_EVENTS = ['ContentAPI.setAttribute', 'ContentAPI.removeItem', 'ContentAPI.addItemOrDrop']

CLASS = 'content.region.asgarnia.burthorpe.quest.heroesquest.GripDialogue'
QUEST = 'content.region.asgarnia.burthorpe.quest.heroesquest.HeroesQuest'
BASE = [['SHIELD_OF_ARRAV', 29, 28, 1, 145, 0, 1, 7], ['LOST_CITY', 83, 82, 3, 147, 0, 1, 6],
        ['MERLINS_CRYSTAL', 87, 86, 6, 14, 0, 1, 7], ['DRAGON_SLAYER', 18, 17, 2, 176, 0, 1, 10]]
NPC = 792
INDEX = 75            # HeroesQuest's index
B = '/save:quest:heroesquest-'
PG, BG = 'phoenix-gang', 'black-arm-gang'
UNSTACKABLE = [1584, 1586]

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


TOOK = B + 'griptookpapers'
DUTIES = B + 'gripsaidduties'


def cases():
    yield from walk('new: no papers', START, 3, (0, 1, 2, 3))
    yield from walk('new: papers', START, 5, (0, 2, 3, 4, 5), inventory={'1584': 1})
    yield case('new: papers not removed', START + C(4), 4, inventory={'1584': 1}, remove=False)
    took = {TOOK: True}
    menu = START
    yield from walk('took', START, 0, (0,), attrs=took)
    for n, depth in ((1, 3), (2, 5), (3, 2)):
        yield from walk(f'took: option {n}', menu + [O(n)], depth, (0, 1, depth), attrs=took)
    yield case('took: an unlisted option', menu + [H(9)], 1, attrs=took)
    told = {TOOK: True, DUTIES: True}
    for n, depth in ((1, 3), (2, 2), (3, 3)):
        yield from walk(f'told: option {n}', menu + [O(n)], depth, (0, 1, depth), attrs=told)
    yield from walk('told: the key held', menu + [O(3)], 3, (1,), attrs=told, inventory={'1586': 1})
    yield case('told: the key, full', menu + [O(3)] + C(2), 3, attrs=told, room=0)
    yield case('told: an unlisted option', menu + [H(9)], 1, attrs=told)
    yield case('papers, then the duties', START + C(5) + [O(2)] + C(5), None, inventory={'1584': 1})
    yield case('unregistered', START + C(1), 1, registered=False)
