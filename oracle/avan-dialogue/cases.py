"""Cases for avan-dialogue: what the original AvanDialogue does, recorded by oracle/avan-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, `attrs`, `inventory`, `bankItems`, ...)
plus the quest kit's `questClasses` (FamilyCrest) and `questStages`. Actions: `register` (the dialogue),
`openId` (Talk-to), `handle` (Continue; an option is its button).
"""

NEEDED_EVENTS = ['ContentAPI.inInventory', 'ContentAPI.removeItem', 'ContentAPI.addItem', 'ContentAPI.setAttribute']

CLASS = 'content.region.misthalin.varrock.quest.familycrest.AvanDialogue'
NPC = 663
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
    for s in (0, 12):
        yield from walk(f'stage {s}', START, 1, (0, 1) if s == 0 else (), stage=s)
    yield from walk('stage 13: the pit', START + [O(1)], 1, (0, 1), stage=13)
    yield case('stage 13: unlisted', START + [H(9)], None, stage=13)
    yield from walk('stage 13: Avan', START + [O(2)], 13, (0, 1, 5, 12, 13), stage=13)
    yield from walk('stage 13: Avan, then talk', START + [O(2)] + C(13) + [TALK], 3, (0, 1), stage=13)
    yield from walk('stage 14', START, 3, (0, 1, 2), stage=14)
    yield from walk('stage 15: no jewellery', START, 2, (0, 1, 2), stage=15)
    yield from walk('stage 15: the ring only', START, 1, (1,), stage=15, inventory=inv(773))
    jewels = inv(773, 774)
    yield from walk('stage 15: the jewellery', START, 7, (0, 1, 2, 6, 7), stage=15, inventory=jewels)
    yield from walk('stage 15: the jewellery, removal refused', START, 2, (), stage=15, inventory=jewels, remove=False)
    yield from walk('stage 16', START, 3, (0, 1, 2), stage=16)
    for s, world in [(17, dict(inventory=inv(779, 782))), (17, dict(bankItems=inv(779, 782))),
                     (18, dict(inventory=inv(779))), (19, {}), (17, {})]:
        yield from walk(f'stage {s}: pieces {world}', START, 5, (0, 1, 2, 3, 4) if s == 17 and not world else (),
                        stage=s, **world)
    yield from walk('stage 20', START, 1, (0,), stage=20)
    yield from gauntlet_cases(START, 776)
    yield case('the quest unregistered', START + C(1), 1, registered=False)
