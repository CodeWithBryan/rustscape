"""Cases for caleb-dialogue: what the original CalebDialogue does, recorded by oracle/caleb-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, `attrs`, `inventory`, `bankItems`, ...)
plus the quest kit's `questClasses` (FamilyCrest) and `questStages`. Actions: `register` (the dialogue),
`openId` (Talk-to), `handle` (Continue; an option is its button).
"""

NEEDED_EVENTS = ['ContentAPI.inInventory', 'ContentAPI.removeItem', 'ContentAPI.addItem', 'ContentAPI.setAttribute']

CLASS = 'content.region.misthalin.varrock.quest.familycrest.CalebDialogue'
NPC = 666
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
    for n in (1, 2):
        yield from walk(f'stage 0: topic {n}', START + C(1) + [O(n)], 1, (0, 1))
    yield case('stage 0: unlisted', START + C(1) + [H(9)], None)
    yield from walk('stage 10', START, 1, (0, 1), stage=10)
    for n in (2, 3):
        yield from walk(f'stage 10: topic {n}', START + C(1) + [O(n)], 1, (0, 1), stage=10)
    yield case('stage 10: unlisted', START + C(1) + [H(9)], None, stage=10)
    me = START + C(1) + [O(1)]
    yield from walk('stage 10: Caleb', me, 3, (0, 1, 2, 3), stage=10)
    rest = me + C(3)
    yield from walk('stage 10: the rest', rest + [O(1)], 3, (0, 1, 2), stage=10)
    yield case('stage 10: unlisted bit', rest + [H(9)], None, stage=10)
    bit = rest + [O(2)]
    yield from walk('stage 10: the bit', bit, 7, (0, 2, 6, 7), stage=10)
    why = bit + C(7)
    yield from walk('stage 10: why not the crest', why + [O(2)], 2, (0, 1), stage=10)
    yield from walk('stage 10: the fish agreed', why + [O(1)], 1, (0, 1), stage=10)
    yield case('stage 10: unlisted fish', why + [H(9)], None, stage=10)
    yield from walk('stage 10: agreed, then talk', why + [O(1)] + C(1) + [TALK], 1, (0,), stage=10)
    all_fish = inv(*FISH)
    yield from walk('stage 11: no fish', START, 3, (0, 1, 2), stage=11)
    yield from walk('stage 11: four fish', START, 2, (1,), stage=11, inventory=inv(*FISH[:4]))
    yield from walk('stage 11: the fish', START, 3, (0, 1, 2, 3), stage=11, inventory=all_fish)
    yield from walk('stage 11: the fish, removal refused', START, 2, (2,), stage=11, inventory=all_fish, remove=False)
    after = START + C(3)
    yield from walk('stage 11: thank you', after + [O(2)], 1, (0, 1), stage=11, inventory=all_fish)
    yield from walk('stage 11: the rest', after + [O(1)], 7, (0, 3, 6, 7), stage=11, inventory=all_fish)
    yield case('stage 11: unlisted', after + [H(9)], None, stage=11, inventory=all_fish)
    for s in (12, 15):
        yield from walk(f'stage {s}', START, 5, (0, 1, 2, 3) if s == 12 else (), stage=s, inventory=inv(780))
    for s, world in [(12, {}), (16, dict(inventory=inv(780, 782))), (16, dict(bankItems=inv(780, 782))),
                     (16, dict(inventory=inv(780))), (19, dict(bankItems=inv(780), inventory=inv(782))), (19, {})]:
        yield from walk(f'stage {s}: pieces {world}', START, 6, (0, 1, 2, 3, 4, 5) if s == 16 and not world else (),
                        stage=s, **world)
    yield from walk('stage 20', START, 1, (0,), stage=20)
    yield from gauntlet_cases(START, 775)
    yield case('the quest unregistered', START + C(1), 1, registered=False)
