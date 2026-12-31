"""Cases for charlie-the-tramp-dialogue: what the original CharlieTheTrampDialogue does, recorded by oracle/charlie-the-tramp-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, attrs, inventory, bankItems, room) plus the
quest kit's `questDefinitions` (Shield of Arrav and Heroes' Quest, unread here, base-only by their constructor values) and
`questStages`. Actions: `register`, `openId` (Talk-to), `openArgs` (a null NPC), `handle` (Continue; an option is its
button). `sweep` is the index of an action whose recorded calls each fail once in turn, or None.
"""

CLASS = 'content.region.misthalin.varrock.quest.shieldofarrav.CharlieTheTrampDialogue'
ARRAV = ['SHIELD_OF_ARRAV', 29, 28, 1, 145, 0, 1, 7]
HEROES = ['HEROES_QUEST', 75, 74, 1, 188, 0, 1, 15]
NPC = 641
SOA, HQ = 29, 75
COINS = 995

NEEDED_EVENTS = ['getAttribute', 'contains', 'remove', 'newItem']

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
    out.setdefault('stackable', [COINS])
    return out, sweep


def walk(name, prefix, steps, sweep_every=True, **kw):
    for n in range(len(steps) + 1):
        actions = prefix + steps[:n]
        yield case(f'{name} {n}', actions, len(actions) - 1 if sweep_every else None, **kw)
    yield case(f'{name}: past the end', prefix + steps + [H()], None, **kw)


def cases():
    start = [REGISTER, TALK]
    menu = start + C(1)
    yield from walk('the menu', start, C(1))
    yield from walk('who are you', menu, [O(1)] + C(2))
    yield from walk('none', menu, [O(2)] + C(2))
    yield from walk('a job', menu, [O(3)] + C(2))
    yield from walk('a coin, none held', menu, [O(4)] + C(2))
    yield from walk('a coin', menu, [O(4)] + C(1), inventory={str(COINS): 5})
    yield case('a coin, not removed', menu + [O(4), H()], 3, inventory={str(COINS): 5}, remove=False)
    yield case('a coin, then talk again', menu + [O(4), H(), TALK, H()], None, inventory={str(COINS): 1})
    alley = menu + [O(5)] + C(2)
    yield from walk('the alley', menu, [O(5)] + C(2))
    yield from walk('the alley: thanks', alley, [O(1)] + C(2))
    for soa, attrs, sweep in [(0, {}, True), (10, {}, True), (30, {}, False), (50, {}, False), (60, {}, False),
                              (100, {}, False), (0, {'black-arm-gang': True}, True), (60, {'black-arm-gang': True}, False),
                              (0, {'phoenix-gang': True}, True), (70, {'phoenix-gang': True}, False)]:
        yield from walk(f'the alley: join at {soa} {attrs}', alley, [O(2)] + C(4), sweep, soa=soa, attrs=attrs)
    yield case('the alley: an unknown button', alley + [H(9), H()], None)
    yield case('an unknown button', menu + [H(9), H()], None)
    yield case('unregistered: join', alley + [O(2)] + C(4), 10, registered=False)
    yield case('null npc', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': [None]}], 1)
