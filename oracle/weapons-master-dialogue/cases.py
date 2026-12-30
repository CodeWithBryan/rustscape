"""Cases for weapons-master-dialogue: what the original WeaponsMasterDialogue, ShieldArravPlugin and CertificatePlugin
do, recorded by oracle/weapons-master-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, attrs, inventory, bankItems, room, `at`: the
player's location) plus the quest kit's `questDefinitions` (Shield of Arrav, base-only by its constructor values) and
`questStages`. Actions: `register` (the dialogue), `registerOption` (a handler's newInstance), `openId` (Talk-to),
`openArgs`, `sceneryOption`, `itemOption`, `useItem` (an item on an item) and `handle` (Continue; an option is its
button). `sweep` is the index of an action whose recorded calls each fail once in turn, or None.
"""

CLASS = 'content.region.misthalin.varrock.quest.shieldofarrav.WeaponsMasterDialogue'
PLUGIN = 'content.region.misthalin.varrock.quest.shieldofarrav.ShieldArravPlugin'
CERT = 'content.region.misthalin.varrock.quest.shieldofarrav.CertificatePlugin'
ARRAV = ['SHIELD_OF_ARRAV', 29, 28, 1, 145, 0, 1, 7]
NPC = 643
SOA = 29
BOOK, REPORT, KEY, PSHIELD, BSHIELD, CROSSBOW = 757, 761, 759, 763, 765, 767
PCERT, BCERT, CERTIFICATE = 11173, 11174, 769

NEEDED_EVENTS = ['addHandler', 'sceneryReplace', 'climb', 'climbLadder', 'handleAutowalkDoor', 'localNpcs',
                 'npcInvisible', 'openComponent', 'findNpc', 'combatAttack', 'removeFire', 'groundCreatePlayer']

SETUP = [{'op': 'register', 'class': CLASS}, {'op': 'registerOption', 'class': PLUGIN},
         {'op': 'registerOption', 'class': CERT}]
N = len(SETUP)
TALK = {'op': 'openId', 'key': NPC, 'npc': 0}
PG = {'phoenix-gang': True}
BG = {'black-arm-gang': True}


def H(b=1):
    return {'op': 'handle', 'b': b}


def O(n):
    """Option n (from 1) of an options interface: its button n + 1."""
    return H(n + 1)


def C(n):
    return [H(1)] * n


def S(id, option, at=(3245, 3385, 0)):
    return {'op': 'sceneryOption', 'id': id, 'option': option, 'at': list(at)}


def I(id, option='read'):
    return {'op': 'itemOption', 'id': id, 'option': option}


def USE(item, with_):
    return {'op': 'useItem', 'item': item, 'with': with_}


def case(name, actions, sweep=None, soa=0, attrs=None, registered=True, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', [NPC])
    out['attrs'] = dict(attrs or {})
    out['questDefinitions'] = [ARRAV] if registered else []
    out['questStages'] = {str(SOA): soa}
    out.setdefault('unstackable', [BOOK, REPORT, KEY, PSHIELD, BSHIELD, CROSSBOW, PCERT, BCERT, CERTIFICATE])
    return out, sweep


def walk(name, prefix, steps, sweep_every=True, **kw):
    for n in range(len(steps) + 1):
        actions = prefix + steps[:n]
        yield case(f'{name} {n}', actions, len(actions) - 1 if sweep_every else None, **kw)
    yield case(f'{name}: past the end', prefix + steps + [H()], None, **kw)


def cases():
    yield case('registration', SETUP, 0)
    for i in range(1, N):
        yield case(f'registration {i}', SETUP, i)
    talk = SETUP + [TALK]
    # WeaponsMasterDialogue.
    yield from walk('master: a stranger', talk, C(2), soa=50)
    yield from walk('master: a Phoenix, weapons', talk, C(2) + [O(1)] + C(2), attrs=PG, soa=70)
    yield from walk('master: a Phoenix, treasure', talk, C(2) + [O(2)] + C(2), attrs=PG, soa=100)
    yield case('master: an unknown button', talk + C(2) + [H(9), H()], None, attrs=PG, soa=70)
    thief = SETUP + [{'op': 'openArgs', 'key': NPC, 'args': [{'npc': 0}, True]}]
    yield from walk('master: stop thief', thief, C(1), soa=60)
    yield case('master: a null npc', SETUP + [{'op': 'openArgs', 'key': NPC, 'args': [None]}] + C(2), N)
    yield case('master: a null npc, the attack', SETUP + [{'op': 'openArgs', 'key': NPC, 'args': [None, True]}]
               + C(1), N + 1)
    yield case('master: unregistered quest', talk + C(2), N, registered=False)
    # ShieldArravPlugin: the bookcase.
    for soa, kw in ((0, {}), (10, {}), (10, {'inventory': {str(BOOK): 1}}), (10, {'bankItems': {str(BOOK): 1}}),
                    (20, {})):
        yield case(f'bookcase at {soa} {sorted(kw)}', SETUP + [S(2402, 'search')], N, soa=soa, **kw)
    yield case('bookcase: no Reldo', SETUP + [S(2402, 'search')], N, soa=10, npcs=[])
    yield case('bookcase: Reldo', SETUP + [S(2402, 'search')], N, soa=10, npcs=[2660])
    # The doors.
    for attrs in ({}, PG, BG):
        for door in (2397, 2399):
            yield case(f'door {door} {sorted(attrs)}', SETUP + [S(door, 'open')], N, attrs=attrs, soa=70)
    for soa in (50, 60, 70, 100):
        for attrs in ({}, {'blackarm-mission': True}):
            for inv in ({}, {str(KEY): 1}):
                yield case(f'weapon store door at {soa} {sorted(attrs)} {sorted(inv)}', SETUP + [S(2398, 'open')],
                           N, attrs=attrs, soa=soa, inventory=inv)
    yield from walk('weapon store door: the stash', SETUP + [S(2398, 'open')], C(1), soa=60,
                    attrs={'blackarm-mission': True})
    # The chest and the cupboard.
    for id, option in ((2403, 'open'), (2404, 'close'), (2400, 'open'), (2401, 'shut'), (2404, 'open'),
                       (2401, 'open')):
        yield case(f'{id} {option}', SETUP + [S(id, option)], N)
    for (id, gang, shield) in ((2404, PG, PSHIELD), (2401, BG, BSHIELD)):
        for soa, attrs, kw in ((70, gang, {}), (70, {}, {}), (60, gang, {}), (100, gang, {}),
                               (70, gang, {'inventory': {str(shield): 1}}), (70, gang, {'bankItems': {str(shield): 1}}),
                               (70, gang, {'room': 0})):
            yield case(f'{id} search at {soa} {sorted(attrs)} {sorted(kw)}', SETUP + [S(id, 'search')], N,
                       soa=soa, attrs=attrs, **kw)
        yield case(f'{id} search, then Continue', SETUP + [S(id, 'search'), H()], None, soa=70, attrs=gang)
    # The ladder.
    for at in ((3188, 3392, 0), (3189, 3392, 0)):
        yield case(f'ladder at {at}', SETUP + [S(24356, 'climb-up', at)], N)
    # The items.
    for id in (CERTIFICATE, PCERT, BCERT, REPORT):
        yield case(f'read {id}', SETUP + [I(id)], N)
    yield case('read the report twice', SETUP + [I(REPORT), I(REPORT)], None)
    for npcs, attrs in (([NPC], {}), ([NPC], PG), ([], {}), ([2660], {}), ([2660, NPC], {})):
        yield case(f'crossbow take {npcs} {sorted(attrs)}', SETUP + [I(CROSSBOW, 'take')], N, npcs=npcs,
                   attrs=attrs, soa=60)
    yield from walk('crossbow take: stop thief', SETUP + [I(CROSSBOW, 'take')], C(1), soa=60)
    yield case('crossbow take: unregistered quest', SETUP + [I(CROSSBOW, 'take')], N, registered=False)
    yield case('report: other option', SETUP + [I(REPORT, 'drop')], None)
    # CertificatePlugin.
    for inv in ({str(PCERT): 1, str(BCERT): 1}, {str(PCERT): 2, str(BCERT): 1}, {str(PCERT): 1}, {str(BCERT): 1},
                {}):
        yield case(f'certificate halves {sorted(inv)}', SETUP + [USE(PCERT, BCERT)], N, inventory=inv)
    yield case('certificate halves, the wrong way', SETUP + [USE(BCERT, PCERT)], None,
               inventory={str(PCERT): 1, str(BCERT): 1})
    yield case('certificate halves, then read', SETUP + [USE(PCERT, BCERT), I(CERTIFICATE)], None,
               inventory={str(PCERT): 1, str(BCERT): 1})
