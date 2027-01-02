"""Cases for achietties-dialogue: what the original AchiettiesDialogue (and the AchiettiesDialogueFile it opens) does, recorded by
oracle/achietties-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, `attrs`, `inventory`, ...) plus the quest
kit's `questClasses` (HeroesQuest), `questDefinitions` (the quests its requirements read) and `questStages`.
Actions: `register` (the dialogue), `openId` (Talk-to), `openArgs`, `handle` (Continue; an option is its button).
"""

NEEDED_EVENTS = ['ContentAPI.removeItem', 'staticLevel']

CLASS = 'content.region.asgarnia.burthorpe.quest.heroesquest.AchiettiesDialogue'
QUEST = 'content.region.asgarnia.burthorpe.quest.heroesquest.HeroesQuest'
BASE = [['SHIELD_OF_ARRAV', 29, 28, 1, 145, 0, 1, 7], ['LOST_CITY', 83, 82, 3, 147, 0, 1, 6],
        ['MERLINS_CRYSTAL', 87, 86, 6, 14, 0, 1, 7], ['DRAGON_SLAYER', 18, 17, 2, 176, 0, 1, 10]]
NPC = 796
INDEX = 75            # HeroesQuest's index
B = '/save:quest:heroesquest-'
PG, BG = 'phoenix-gang', 'black-arm-gang'
UNSTACKABLE = [1583, 2149, 1579]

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
    out.setdefault('levels', LEVELS)
    out.setdefault('questPoints', 55)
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


DONE = {29: 100, 83: 100, 87: 100, 18: 100}
LEVELS = {'15': 25, '14': 50, '10': 53, '7': 53}
ITEMS = {'1583': 1, '2149': 1, '1579': 1}


def cases():
    yield from walk('stage 0', START, 2, (0, 1, 2))
    menu = START + C(2)
    yield from walk('stage 0: refused', menu + [O(1)], 3, (0, 3))
    yield from walk('stage 0: refused, 54 points', menu + [O(1)], 1, (1,), levels=LEVELS, questPoints=54, others=DONE)
    yield from walk('stage 0: refused, Herblore 24', menu + [O(1)], 1, (), levels={**LEVELS, '15': 24},
                    questPoints=60, others=DONE)
    yield from walk('stage 0: refused, no Dragon Slayer', menu + [O(1)], 1, (), levels=LEVELS, questPoints=60,
                    others={**DONE, 18: 10})
    met = dict(levels=LEVELS, questPoints=55, others=DONE)
    yield from walk('stage 0: met', menu + [O(1)], 3, (0, 1, 2, 3), **met)
    for n in (1, 2, 3, 4):
        yield from walk(f'stage 0: met, hint {n}', menu + [O(1)] + C(3) + [O(n)], 2, (0, 1, 2) if n == 1 else (), **met)
    yield case('stage 0: met, an unlisted hint', menu + [O(1)] + C(3) + [H(9)], 4, **met)
    yield case('stage 0: met at stage 1 already', menu + [O(1)] + C(3), None, stage=1, **met)
    yield from walk('stage 0: the foremost heroes', menu + [O(2)], 2, (0, 1, 2))
    yield case('stage 0: an unlisted option', menu + [H(9)], 2)
    for s in (1, 2, 3, 4):
        yield from walk(f'stage {s}', START, 6, (0, 1, 4, 5) if s in (1, 2) else (), stage=s)
        for n in (1, 2, 3, 4):
            yield from walk(f'stage {s}: hint {n}', START + C(5) + [O(n)], 2, (0, 1, 2) if s == 1 else (), stage=s)
    yield from walk('stage 6 without the items', START, 5, (0, 1, 2, 5), stage=6)
    yield from walk('stage 6 without the items: hint', START + C(5) + [O(3)], 2, (1, 2), stage=6)
    yield from walk('stage 6 with two items', START, 3, (2,), stage=6, inventory={'1583': 1, '2149': 1})
    yield from walk('stage 6 with the items', START, 7, (0, 2, 5, 6, 7), stage=6, inventory=ITEMS)
    yield case('stage 6 with the items, the feather not removed', START + C(6), 6, stage=6, inventory=ITEMS,
               remove=False)
    yield from walk('stage 100', START, 2, (0, 1, 2), stage=100)
    for s in (5, 7, 99, -1):
        yield case(f'stage {s}: no clause', START + C(1), 1, stage=s)
    yield case('unregistered', START + C(1), 1, registered=False)
    yield case('null npc', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': [None]}], 1)
