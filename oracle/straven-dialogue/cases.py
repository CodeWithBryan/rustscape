"""Cases for straven-dialogue: what the original StravenDialogue does, recorded by oracle/straven-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, attrs, inventory, bankItems, room) plus the
quest kit's `questDefinitions` (Shield of Arrav and Heroes' Quest, base-only by their constructor values) and
`questStages`. Actions: `register`, `openId` (Talk-to), `openArgs` (a null NPC), `handle` (Continue; an option is its
button). `sweep` is the index of an action whose recorded calls each fail once in turn, or None.
"""

CLASS = 'content.region.misthalin.varrock.quest.shieldofarrav.StravenDialogue'
ARRAV = ['SHIELD_OF_ARRAV', 29, 28, 1, 145, 0, 1, 7]
HEROES = ['HEROES_QUEST', 75, 74, 1, 188, 0, 1, 15]
NPC = 644
SOA, HQ = 29, 75
REPORT, KEY = 761, 759

NEEDED_EVENTS = ['getAttribute', 'setAttribute', 'add', 'remove', 'groundCreatePlayer']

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
    out.setdefault('unstackable', [REPORT, KEY, 1579])
    return out, sweep


def walk(name, prefix, steps, sweep_every=True, **kw):
    for n in range(len(steps) + 1):
        actions = prefix + steps[:n]
        yield case(f'{name} {n}', actions, len(actions) - 1 if sweep_every else None, **kw)
    yield case(f'{name}: past the end', prefix + steps + [H()], None, **kw)


def cases():
    start = [REGISTER, TALK]
    PM = {'phoenix-mission': True}
    PG = {'phoenix-gang': True}
    # Before the Phoenix Gang's lead (and any stage without a branch): the brush-off.
    for soa in (0, 10, 30, 99):
        yield from walk(f'stage {soa}', start, C(3), sweep_every=soa == 0, soa=soa)
    # 40 to 60: the mission offered.
    for soa in (40, 50, 60):
        menu = start + C(2)
        sweep = soa == 40
        yield from walk(f'stage {soa}: the menu', start, C(2), sweep, soa=soa)
        yield from walk(f'stage {soa}: who you are', menu, [O(1)] + C(6) + [O(1)] + C(11), sweep, soa=soa)
        yield from walk(f'stage {soa}: just checking', menu, [O(1)] + C(6) + [O(2)] + C(3), sweep, soa=soa)
        yield from walk(f'stage {soa}: a job', menu, [O(2)] + C(2), sweep, soa=soa)
        yield from walk(f'stage {soa}: why not', menu, [O(3)] + C(2), sweep, soa=soa)
        yield case(f'stage {soa}: an unknown button', menu + [H(9), H()], None, soa=soa)
    # 60 without the mission: the door, then nothing (stage 100 has no case).
    yield from walk('stage 60, the black arm mission', start, C(2), soa=60, attrs={'blackarm-mission': True})
    # 60 with the mission: the report.
    yield from walk('stage 60: no report', start, C(4), soa=60, attrs=PM)
    yield from walk('stage 60: the report', start, C(8), soa=60, attrs=PM, inventory={str(REPORT): 1})
    yield case('stage 60: the report, full', start + C(8), 9, soa=60, attrs=PM, inventory={str(REPORT): 1}, room=0)
    yield case('stage 60: the report, not removed', start + C(8), 9, soa=60, attrs=PM, inventory={str(REPORT): 1},
               remove=False)
    yield case('stage 60: the report given, then on', start + C(10), None, soa=60, attrs=PM,
               inventory={str(REPORT): 1})
    # 70 and 100: the gang member.
    for soa in (70, 100):
        sweep = soa == 70
        held = {str(KEY): 1}
        yield from walk(f'stage {soa}: not a member', start, C(1), sweep, soa=soa)
        yield from walk(f'stage {soa}: the key lost', start, C(4), sweep, soa=soa, attrs=PG)
        yield case(f'stage {soa}: the key lost, full', start + C(3), 3, soa=soa, attrs=PG, room=0)
        yield from walk(f'stage {soa}: the key banked', start, C(1), sweep, soa=soa, attrs=PG, bankItems=held)
        menu = start + C(1)
        yield from walk(f'stage {soa}: treasure', menu, [O(1)] + C(4), sweep, soa=soa, attrs=PG, inventory=held)
        yield from walk(f'stage {soa}: thieving', menu, [O(2)] + C(2), sweep, soa=soa, attrs=PG, inventory=held)
        yield from walk(f'stage {soa}: the black arm', menu, [O(3)] + C(2), sweep, soa=soa, attrs=PG, inventory=held)
        yield case(f'stage {soa}: an unknown button', menu + [H(9), H()], None, soa=soa, attrs=PG, inventory=held)
    # 100, a Phoenix member with Heroes' Quest done or not started: the member's lines.
    for hq in (0, 100):
        yield from walk(f'stage 100, heroes {hq}', start, C(1), soa=100, hq=hq, attrs=PG)
    # 100, a Phoenix member with Heroes' Quest under way: StravenDialogueFile.
    candle = {'1577': 1}
    yield from walk('heroes 1: the errand', start, C(7), soa=100, hq=1, attrs=PG)
    for hq in (2, 3, 4):
        yield from walk(f'heroes {hq}: again', start, C(7), hq == 2, soa=100, hq=hq, attrs=PG)
    yield from walk('heroes 5: no candlestick', start, C(7), soa=100, hq=5, attrs=PG)
    yield from walk('heroes 5: the candlestick', start, C(7), soa=100, hq=5, attrs=PG, inventory=candle)
    yield case('heroes 5: the candlestick, not removed', start + C(5), 5, soa=100, hq=5, attrs=PG,
               inventory=candle, remove=False)
    yield case('heroes 5: the candlestick, full', start + C(5), 5, soa=100, hq=5, attrs=PG, inventory=candle,
               room=0)
    yield from walk('heroes 6: a spare', start, C(3), soa=100, hq=6, attrs=PG)
    yield from walk('heroes 99', start, C(2), soa=100, hq=99, attrs=PG)
    yield case('heroes 2: null npc', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': [None]}], 1, soa=100, hq=2,
               attrs=PG)
    yield case('unregistered', start, 1, registered=False)
    yield case('null npc', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': [None]}], 1)
