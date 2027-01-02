"""Cases for katrine-dialogue: what the original KatrineDialogue does, recorded by oracle/katrine-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, attrs, inventory, bankItems, room) plus the
quest kit's `questDefinitions` (Shield of Arrav and Heroes' Quest, base-only by their constructor values) and
`questStages`. Actions: `register`, `openId` (Talk-to), `openArgs` (a null NPC), `handle` (Continue; an option is its
button). `sweep` is the index of an action whose recorded calls each fail once in turn, or None.
"""

CLASS = 'content.region.misthalin.varrock.quest.shieldofarrav.KatrineDialogue'
ARRAV = ['SHIELD_OF_ARRAV', 29, 28, 1, 145, 0, 1, 7]
HEROES = ['HEROES_QUEST', 75, 74, 1, 188, 0, 1, 15]
NPC = 642
SOA, HQ = 29, 75
CROSSBOW = 767

NEEDED_EVENTS = ['getAttribute', 'setAttribute', 'remove']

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
    out.setdefault('unstackable', [CROSSBOW, 1579, 1577])
    return out, sweep


def walk(name, prefix, steps, sweep_every=True, **kw):
    for n in range(len(steps) + 1):
        actions = prefix + steps[:n]
        yield case(f'{name} {n}', actions, len(actions) - 1 if sweep_every else None, **kw)
    yield case(f'{name}: past the end', prefix + steps + [H()], None, **kw)


def cases():
    start = [REGISTER, TALK]
    BM = {'blackarm-mission': True}
    BG = {'black-arm-gang': True}
    PG = {'phoenix-gang': True}
    bows = {str(CROSSBOW): 2}
    # Before Charlie's lead: the two topics.
    for soa in (0, 40, 99):
        sweep = soa == 0
        yield from walk(f'stage {soa}: the menu', start, C(2), sweep, soa=soa)
        yield from walk(f'stage {soa}: business', start + C(2), [O(1)] + C(2), sweep, soa=soa)
        yield from walk(f'stage {soa}: riches', start + C(2), [O(2)] + C(2), sweep, soa=soa)
        yield case(f'stage {soa}: an unknown button', start + C(2) + [H(9), H()], None, soa=soa)
    # 50 and 60 (no mission): the gang's business.
    for soa, attrs in ((50, {}), (60, {}), (60, {'phoenix-mission': True})):
        sweep = soa == 50
        menu = start + C(2)
        kw = dict(soa=soa, attrs=attrs)
        yield from walk(f'stage {soa} {attrs}: the menu', start, C(2), sweep, **kw)
        gang = menu + [O(1)] + C(2)
        yield from walk(f'stage {soa} {attrs}: secret', gang, [O(1)] + C(2), sweep, **kw)
        join = gang + [O(1)] + C(2)
        yield from walk(f'stage {soa} {attrs}: join, try', join, [O(1)] + C(4) + [O(1)] + C(17) + [O(1)] + C(2), sweep, **kw)
        yield from walk(f'stage {soa} {attrs}: join, honest, easier', join, [O(1)] + C(4) + [O(2)] + C(15) + [O(2)] + C(2), sweep, **kw)
        yield from walk(f'stage {soa} {attrs}: hints', gang + [O(1)] + C(1), [O(2)] + C(2), sweep, **kw)
        yield from walk(f'stage {soa} {attrs}: the door', gang + [O(1)] + C(1), [O(3)] + C(3), sweep, **kw)
        yield from walk(f'stage {soa} {attrs}: charlie', gang, [O(2)] + C(2), sweep, **kw)
        yield from walk(f'stage {soa} {attrs}: everyone', gang, [O(3)] + C(5), sweep, **kw)
        yield from walk(f'stage {soa} {attrs}: business', menu, [O(2)] + C(2), sweep, **kw)
        yield from walk(f'stage {soa} {attrs}: riches', menu, [O(3)] + C(2), sweep, **kw)
        yield case(f'stage {soa} {attrs}: an unknown button', menu + [H(9), H()], None, **kw)
    # 60 with the mission: the crossbows.
    yield from walk('stage 60: no crossbows', start, C(4), soa=60, attrs=BM)
    yield from walk('stage 60: one crossbow', start, C(4), soa=60, attrs=BM, inventory={str(CROSSBOW): 1})
    yield from walk('stage 60: the crossbows', start, C(4), soa=60, attrs=BM, inventory=bows)
    yield case('stage 60: the crossbows, not removed', start + C(3), 3, soa=60, attrs=BM, inventory=bows, remove=False)
    yield case('stage 60: the crossbows, given then on', start + C(6), None, soa=60, attrs=BM, inventory=bows)
    # 70 to 100: a member, a Phoenix member.
    for soa in (70, 80, 90, 100):
        sweep = soa == 70
        yield from walk(f'stage {soa}: hey', start, C(2), sweep, soa=soa, attrs=BG)
        yield from walk(f'stage {soa}: phoenix', start, C(3), sweep, soa=soa, attrs=PG)
        yield from walk(f'stage {soa}: neither', start, C(2), None, soa=soa)
    for hq in (0, 100):
        yield from walk(f'stage 100, heroes {hq}', start, C(2), soa=100, hq=hq, attrs=BG)
    # 100, a Black Arm member with Heroes' Quest under way: KatrineDialogueFile.
    candle = {'1577': 1}
    yield from walk('heroes 1: the menu', start, C(2), soa=100, hq=1, attrs=BG)
    yield from walk('heroes 1: those people', start + C(2), [O(1)] + C(4), soa=100, hq=1, attrs=BG)
    yield from walk('heroes 1: master thief', start + C(2), [O(2)] + C(11), soa=100, hq=1, attrs=BG)
    yield case('heroes 1: an unknown button', start + C(2) + [H(9), H()], None, soa=100, hq=1, attrs=BG)
    for hq in (2, 3, 4):
        yield from walk(f'heroes {hq}: again', start, C(9), hq == 2, soa=100, hq=hq, attrs=BG)
    yield from walk('heroes 5: no candlestick', start, C(9), soa=100, hq=5, attrs=BG)
    yield from walk('heroes 5: those people', start, [O(1)] + C(4), soa=100, hq=5, attrs=BG, inventory=candle)
    yield from walk('heroes 5: the candlestick', start, [O(2)] + C(7), soa=100, hq=5, attrs=BG, inventory=candle)
    yield case('heroes 5: the candlestick, not removed', start + [O(2)] + C(6), 7, soa=100, hq=5, attrs=BG,
               inventory=candle, remove=False)
    yield case('heroes 5: the candlestick, full', start + [O(2)] + C(6), 7, soa=100, hq=5, attrs=BG,
               inventory=candle, room=0)
    yield case('heroes 5: the candlestick at 6', start + [O(2)] + C(6), None, soa=100, hq=6, attrs=BG,
               inventory=candle)
    yield from walk('heroes 6: a spare', start, C(3), soa=100, hq=6, attrs=BG)
    yield from walk('heroes 99', start, C(2), soa=100, hq=99, attrs=BG)
    yield case('heroes 2: null npc', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': [None]}], 1, soa=100, hq=2,
               attrs=BG)
    yield case('unregistered', start, 1, registered=False)
    yield case('null npc', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': [None]}], 1)
