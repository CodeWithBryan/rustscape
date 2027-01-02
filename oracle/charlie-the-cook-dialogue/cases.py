"""Cases for charlie-the-cook-dialogue: what the original CharlieTheCookDialogue (and the CharlieTheCookDialogueFile it opens) does, recorded by
oracle/charlie-the-cook-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, `attrs`, `inventory`, ...) plus the quest
kit's `questClasses` (HeroesQuest), `questDefinitions` (the quests its requirements read) and `questStages`.
Actions: `register` (the dialogue), `openId` (Talk-to), `openArgs`, `handle` (Continue; an option is its button).
"""

NEEDED_EVENTS = []

CLASS = 'content.region.asgarnia.burthorpe.quest.heroesquest.CharlieTheCookDialogue'
QUEST = 'content.region.asgarnia.burthorpe.quest.heroesquest.HeroesQuest'
BASE = [['SHIELD_OF_ARRAV', 29, 28, 1, 145, 0, 1, 7], ['LOST_CITY', 83, 82, 3, 147, 0, 1, 6],
        ['MERLINS_CRYSTAL', 87, 86, 6, 14, 0, 1, 7], ['DRAGON_SLAYER', 18, 17, 2, 176, 0, 1, 10]]
NPC = 794
INDEX = 75            # HeroesQuest's index
B = '/save:quest:heroesquest-'
PG, BG = 'phoenix-gang', 'black-arm-gang'
UNSTACKABLE = []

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
    for s, attrs in ((0, {}), (3, {}), (3, {BG: True}), (2, {PG: True}), (3, {PG: True}), (4, {PG: True})):
        phoenix = s >= 3 and attrs.get(PG)
        sw = (0, 1) if (s, attrs) == (3, {PG: True}) else ()
        yield from walk(f'stage {s} {attrs}', START, 1, sw, stage=s, attrs=attrs)
        for n in ((1, 2, 3) if phoenix else (1,)):
            yield from walk(f'stage {s} {attrs}: option {n}', START + C(1) + [O(n)], 2, sw, stage=s, attrs=attrs)
        if phoenix:
            for first in (1, 2):
                after = START + C(1) + [O(first)] + C(2)
                yield from walk(f'stage {s}: {first}, sun', after + [O(1)], 11, (0, 1, 10, 11) if sw else (),
                                stage=s, attrs=attrs)
                yield from walk(f'stage {s}: {first}, candlesticks', after + [O(2)], 8, (0, 7, 8) if sw else (),
                                stage=s, attrs=attrs)
            yield case(f'stage {s}: an unlisted option', START + C(1) + [H(9)], 2, stage=s, attrs=attrs)
    yield case('unregistered', START + C(1), 1, registered=False)
