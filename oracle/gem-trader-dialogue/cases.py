"""Cases for gem-trader-dialogue: what the original GemTraderDialogue does, recorded by oracle/gem-trader-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world plus the quest kit's `questClasses` (FamilyCrest)
and `questStages`. Actions: `register` (the dialogue), `openId` (Talk-to), `handle` (Continue; an option is its
button).
"""

NEEDED_EVENTS = ['openShop']

CLASS = 'content.region.desert.alkharid.dialogue.GemTraderDialogue'
NPC = 540
QUEST = 'content.region.misthalin.varrock.quest.familycrest.FamilyCrest'
INDEX = 59            # FamilyCrest's index
MET = {'12': 40, '13': 40, '14': 40, '6': 59}
GAUNTLETS = [775, 776, 777, 778]
PIECES = [779, 780, 781, 782]
FISH = [315, 329, 361, 365, 373]
JEWELS = [773, 774, 2365, 1603, 1592, 1597, 446]
UNSTACKABLE = GAUNTLETS + PIECES + FISH + JEWELS + [175, 177, 179, 2446, 229]
KEY = 'family-crest:gauntlets'


def H(b):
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
    out.setdefault('unstackable', UNSTACKABLE)
    out.setdefault('stackable', [995])
    out.setdefault('questRandom', [0])
    out.setdefault('skills', MET)
    out['bank'] = {'remove': out.pop('remove', True)}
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


def inv(*ids, **amounts):
    out = {str(i): 1 for i in ids}
    out.update({k: v for k, v in amounts.items()})
    return out


REGISTER = {'op': 'register', 'class': CLASS}
TALK = {'op': 'openId', 'key': NPC, 'npc': 0}
START = [REGISTER, TALK]


def cases():
    for s in (0, 11, 13, 100):
        yield from walk(f'stage {s}', START, 1, (0, 1), stage=s)
        for n in (1, 2):
            yield from walk(f'stage {s}: option {n}', START + C(1) + [O(n)], 2, (0, 1), stage=s)
        yield case(f'stage {s}: option 3', START + C(1) + [H(4)], None, stage=s)
        yield case(f'stage {s}: unlisted', START + C(1) + [H(9)], None, stage=s)
    yield from walk('stage 12', START, 1, (0, 1), stage=12)
    for n in (1, 2):
        yield from walk(f'stage 12: option {n}', START + C(1) + [O(n)], 2, (0, 1), stage=12)
    yield from walk('stage 12: Avan', START + C(1) + [O(3)], 6, (0, 1, 2, 3, 4, 5), stage=12)
    yield case('stage 12: unlisted', START + C(1) + [H(9)], None, stage=12)
    yield case('stage 12: shop refused', START + C(1) + [O(1)], 3, stage=12, shop=False)
    yield from walk('stage 12: Avan, then talk', START + C(1) + [O(3)] + C(5) + [TALK], 2, (0,), stage=12)
    yield case('the quest unregistered', START + C(1), 1, registered=False)
    yield from walk('the quest unregistered: option 1', START + C(1) + [O(1)], 1, (0,), registered=False)
