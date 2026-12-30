"""Cases for baraek-dialogue: what the original BaraekDialogue does, recorded by oracle/baraek-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, attrs, inventory, bankItems, room) plus the
quest kit's `questDefinitions` (Shield of Arrav and Heroes' Quest, base-only by their constructor values) and
`questStages`. Actions: `register`, `openId` (Talk-to), `openArgs` (a null NPC), `handle` (Continue; an option is its
button). `sweep` is the index of an action whose recorded calls each fail once in turn, or None.
"""

CLASS = 'content.region.misthalin.varrock.dialogue.BaraekDialogue'
ARRAV = ['SHIELD_OF_ARRAV', 29, 28, 1, 145, 0, 1, 7]
HEROES = ['HEROES_QUEST', 75, 74, 1, 188, 0, 1, 15]
NPC = 547
SOA, HQ = 29, 75
FUR, COINS = 6814, 995

NEEDED_EVENTS = ['add', 'remove', 'groundCreatePlayer', 'containsItem']

REGISTER = {'op': 'register', 'class': CLASS}
TALK = {'op': 'openId', 'key': NPC, 'npc': 0}


def H(b=1):
    return {'op': 'handle', 'b': b}


def O(n):
    """Option n (from 1) of an options interface: its button n + 1."""
    return H(n + 1)


def C(n):
    return [H(1)] * n


def case(name, actions, sweep=None, soa=0, hq=0, attrs=None, registered=True, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', [NPC])
    out['attrs'] = dict(attrs or {})
    out['questDefinitions'] = [ARRAV, HEROES] if registered else []
    out['questStages'] = {str(SOA): soa, str(HQ): hq}
    out.setdefault('unstackable', [FUR])
    out.setdefault('stackable', [COINS])
    return out, sweep


def walk(name, prefix, steps, sweep_every=True, **kw):
    for n in range(len(steps) + 1):
        actions = prefix + steps[:n]
        yield case(f'{name} {n}', actions, len(actions) - 1 if sweep_every else None, **kw)
    yield case(f'{name}: past the end', prefix + steps + [H()], None, **kw)


def cases():
    start = [REGISTER, TALK]
    coins = {str(COINS): 100}
    fur = {str(FUR): 1}
    both = {str(COINS): 100, str(FUR): 1}
    for soa in (0, 20, 50):
        sweep = soa == 0
        yield from walk(f'stage {soa}: sell', start, [O(1)] + C(2) + [O(1)] + C(2), sweep, soa=soa, inventory=coins)
        yield from walk(f'stage {soa}: sell, poor', start, [O(1)] + C(2) + [O(1)] + C(2), sweep, soa=soa)
        yield case(f'stage {soa}: sell, full', start + [O(1)] + C(2) + [O(1)] + C(1), 6, soa=soa, inventory=coins, room=0)
        yield from walk(f'stage {soa}: sell, outrage', start, [O(1)] + C(2) + [O(2)] + C(2), sweep, soa=soa)
        yield from walk(f'stage {soa}: quest', start, [O(2)] + C(2), sweep, soa=soa)
        yield from walk(f'stage {soa}: with fur, sell', start, [O(1)] + C(1), sweep, soa=soa, inventory=both)
        yield from walk(f'stage {soa}: with fur, quest', start, [O(2)] + C(2), sweep, soa=soa, inventory=fur)
        yield from walk(f'stage {soa}: with fur, buy', start, [O(3)] + C(4) + [O(1)] + C(2), sweep, soa=soa, inventory=fur)
        yield case(f'stage {soa}: with fur, buy, full', start + [O(3)] + C(4) + [O(1)], 7, soa=soa, inventory=fur, room=0)
        yield from walk(f'stage {soa}: with fur, keep', start, [O(3)] + C(4) + [O(2)] + C(2), sweep, soa=soa, inventory=fur)
        yield case(f'stage {soa}: an unknown button', start + [H(9), H()], None, soa=soa)
    for soa in (30, 40):
        sweep = soa == 30
        bribe = [O(1)] + C(6)
        yield from walk(f'stage {soa}: phoenix, pay', start, bribe + [O(1)] + C(4), sweep, soa=soa, inventory=coins)
        yield from walk(f'stage {soa}: phoenix, pay, poor', start, bribe + [O(1)] + C(2), sweep, soa=soa)
        yield case(f'stage {soa}: phoenix, pay, not removed', start + bribe + [O(1), H()], 10, soa=soa, inventory=coins, remove=False)
        yield from walk(f'stage {soa}: phoenix, bribery', start, bribe + [O(2)] + C(2), sweep, soa=soa)
        yield from walk(f'stage {soa}: phoenix, richer', start, bribe + [O(3)] + C(2), sweep, soa=soa)
        yield from walk(f'stage {soa}: sell', start, [O(2)] + C(2) + [O(1)] + C(2), sweep, soa=soa, inventory=coins)
        yield from walk(f'stage {soa}: quest', start, [O(3)] + C(2), sweep, soa=soa)
        yield from walk(f'stage {soa}: with fur, phoenix', start, [O(1)] + C(2), sweep, soa=soa, inventory=fur)
        yield from walk(f'stage {soa}: with fur, buy', start, [O(2)] + C(4) + [O(1)] + C(2), sweep, soa=soa, inventory=fur)
        yield from walk(f'stage {soa}: with fur, quest', start, [O(3)] + C(2), sweep, soa=soa, inventory=fur)
        yield from walk(f'stage {soa}: with fur, sell', start, [O(4)] + C(2) + [O(1)] + C(2), sweep, soa=soa, inventory=both)
        yield case(f'stage {soa}: an unknown button', start + [H(9), H()], None, soa=soa)
    # Paid at 30, then on at 40: the rest of the directions (40's branch falls into 30's).
    yield case('paid, then talk again', start + [O(1)] + C(6) + [O(1)] + C(4) + [TALK, O(1)] + C(2), None, soa=30, inventory=coins)
    yield case('unregistered', start, 1, registered=False)
    yield case('null npc', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': [None]}], 1)
