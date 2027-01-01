"""Cases for dimintheis-dialogue: what the original DimintheisDialogue does, recorded by
oracle/dimintheis-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, `attrs`, `inventory`, `bankItems`, ...)
plus the quest kit's `questClasses` (FamilyCrest), `questStages` and `skills` (its requirements' current levels).
Actions: `register` (the dialogue), `openId` (Talk-to), `handle` (Continue; an option is its button).
"""

NEEDED_EVENTS = ['ContentAPI.hasAnItem', 'ContentAPI.addItem', 'ContentAPI.setAttribute', 'ContentAPI.removeItem']

CLASS = 'content.region.misthalin.varrock.quest.familycrest.DimintheisDialogue'
NPC = 8171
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


def gauntlet_cases(start, giving):
    """The completed quest's gauntlets (stages 6000 to 6002): each SwapGauntletsHelper answer."""
    yield from walk('complete: never mind', start + [O(2)], 2, (0, 1), stage=100)
    yield case('complete: unlisted', start + [H(9)], 1, stage=100)
    ask = start + [O(1)]
    for attrs in [None, {KEY: 778}, {KEY: giving}]:
        yield case(f'complete: the fee {attrs}', ask, len(ask) - 1, stage=100, attrs=attrs)
    other = [g for g in GAUNTLETS if g != giving]
    for name, inventory, attrs in [
            ('already held', inv(giving), None),
            ('none held', {}, None),
            ('free swap', inv(other[0]), None),
            ('free swap, two others', inv(other[0], other[1]), None),
            ('paid, no coins', inv(other[1]), {KEY: other[1]}),
            ('paid, too few coins', dict(inv(other[1]), **{'995': 24999}), {KEY: other[1]}),
            ('paid', dict(inv(other[1]), **{'995': 25000}), {KEY: other[1]}),
            ('paid from family attr', dict(inv(778), **{'995': 30000}), {KEY: 776 if giving != 776 else 775})]:
        path = ask + C(1) + [O(1)]
        yield case(f'complete: {name}', path, len(path) - 1, stage=100, inventory=inventory, attrs=attrs)
        yield case(f'complete: {name}, on', path + C(1), None, stage=100, inventory=inventory, attrs=attrs)
    yield case('complete: no thanks', ask + C(1) + [O(2)], None, stage=100, inventory=inv(giving))
    yield case('complete: unlisted choice', ask + C(1) + [H(9)], None, stage=100)

REGISTER = {'op': 'register', 'class': CLASS}
TALK = {'op': 'openId', 'key': NPC, 'npc': 0}
START = [REGISTER, TALK]


def cases():
    yield from walk('stage 0', START, 1, (0, 1))
    yield case('stage 0: unlisted topic', START + C(1) + [H(9)], 2)
    yield from walk('stage 0: beggar', START + C(1) + [O(2)], 1, (0, 1))
    king = START + C(1) + [O(1)]
    yield from walk('stage 0: the king', king, 1, (0, 1))
    yield case('stage 0: the king, unlisted', king + C(1) + [H(9)], None)
    yield from walk('stage 0: why would he', king + C(1) + [O(1)], 6, (0, 5, 6))
    yield from walk('stage 0: where (king)', king + C(1) + [O(2)], 4, (0, 4))
    adv = START + C(1) + [O(3)]
    yield from walk('stage 0: adventurer', adv, 1, (0, 1))
    for n in (1, 2, 3):
        yield from walk(f'stage 0: adventurer topic {n}', adv + C(1) + [O(n)], 2, (0,))
    yield case('stage 0: adventurer, unlisted', adv + C(1) + [H(9)], None)
    story = king + C(1) + [O(1)] + C(6)
    yield from walk('stage 0: story, not interested', story + [O(2)], 1, (0, 1))
    yield case('stage 0: story, unlisted', story + [H(9)], None)
    sons = story + [O(1)]
    yield from walk('stage 0: the sons', sons, 4, (0, 3, 4))
    ask = sons + C(4)
    yield from walk('stage 0: refused', ask + [O(2)], 1, (0, 1))
    yield case('stage 0: accept, unlisted', ask + [H(9)], None)
    yield from walk('stage 0: accepted', ask + [O(1)], 3, (0, 1, 2))
    yield from walk('stage 0: accepted, then talk', ask + [O(1)] + C(2) + [TALK], 3, (0, 3))
    low = dict(MET)
    low['6'] = 58
    yield from walk('stage 0: accepted, requirements unmet', ask + [O(1)], 2, (1,), skills=low)
    for s in (10, 11):
        yield from walk(f'stage {s}', START, 3, (0, 1, 2) if s == 10 else ())
    for s in (12, 19):
        yield from walk(f'stage {s}', START, 2, (0, 1) if s == 12 else ())
    yield from walk('stage 20: the crest', START, 6, (0, 5, 6), inventory=inv(782))
    yield from walk('stage 20: the crest, then talk', START + C(6) + [TALK], 2, (0, 1), stage=20, inventory=inv(782))
    yield from walk('stage 20: no crest', START, 1, (0,), stage=20)
    yield from walk('stage 20: the crest in the bank', START, 1, (), stage=20, bankItems=inv(782))
    yield case('stage 21', START + C(1), 1, stage=21)
    for name, world in [('inventory', dict(inventory=inv(775))), ('equipment', dict(equipment=inv(776))),
                        ('bank', dict(bankItems=inv(777))), ('secondary bank', dict(bankSecondary=inv(778)))]:
        yield from walk(f'complete, gauntlets in the {name}', START, 2, (0, 1), stage=100, **world)
    for attrs in [None, {KEY: 777}]:
        yield from walk(f'complete, gauntlets lost {attrs}', START, 3, (0, 1, 2), stage=100, attrs=attrs)
    yield case('complete, gauntlets lost, then talk', START + C(2) + [TALK] + C(1), 4, stage=100)
    yield case('the quest unregistered', START + C(1), 1, registered=False)
