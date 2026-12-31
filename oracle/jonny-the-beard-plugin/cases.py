"""Cases for jonny-the-beard-plugin: what the original JonnytheBeardPlugin does, recorded by oracle/jonny-the-beard-plugin/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, attrs, inventory, bankItems, room) plus the
quest kit's `questDefinitions` (Shield of Arrav and Heroes' Quest, base-only by their constructor values) and
`questStages`. Actions: `register`, `openId` (Talk-to), `openArgs` (a null NPC), `handle` (Continue; an option is its
button). `sweep` is the index of an action whose recorded calls each fail once in turn, or None.
"""

CLASS = 'content.region.misthalin.varrock.quest.shieldofarrav.JonnytheBeardPlugin'
ARRAV = ['SHIELD_OF_ARRAV', 29, 28, 1, 145, 0, 1, 7]
HEROES = ['HEROES_QUEST', 75, 74, 1, 188, 0, 1, 15]
NPC = 645
SOA, HQ = 29, 75
REPORT, KEY = 761, 759

NEEDED_EVENTS = ['getAttribute']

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
    out.setdefault('unstackable', [REPORT, KEY])
    return out, sweep


def walk(name, prefix, steps, sweep_every=True, **kw):
    for n in range(len(steps) + 1):
        actions = prefix + steps[:n]
        yield case(f'{name} {n}', actions, len(actions) - 1 if sweep_every else None, **kw)
    yield case(f'{name}: past the end', prefix + steps + [H()], None, **kw)


def cases():
    start = [REGISTER, TALK]
    yield from walk('the beer', start, C(2))
    yield from walk('the beer at 60, the black arm mission', start, C(2), soa=60, attrs={'blackarm-mission': True})
    yield from walk('the phoenix mission', start, [], soa=60, attrs={'phoenix-mission': True})
    yield case('the phoenix mission false', start + C(1), 1, attrs={'phoenix-mission': False})
    yield case('a text attribute', start, 1, attrs={'phoenix-mission': 'yes'})
    yield case('null npc', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': [None]}], 1)
    yield case('null npc: continue', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': [None]}, H()], 2)
