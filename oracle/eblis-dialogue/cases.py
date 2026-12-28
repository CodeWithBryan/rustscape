"""Cases for eblis-dialogue: what the original EblisDialogue (and the EblisDialogueFile it opens) does, recorded by
oracle/eblis-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, `attrs`, ...) plus the quest kit's
`questClasses` (DesertTreasure, registered through ClassScanner's QUEST branch) and `questStages`. Actions:
`register` (the dialogue), `openId` (Talk-to), `openArgs`, `handle` (Continue; an option is its button).
"""

UNSTACKABLE = []
STACKABLE = []
P = '/save:quest:deserttreasure-'
COUNTS = [('countmagiclogs', 12), ('countsteelbars', 6), ('countmoltenglass', 6), ('countbones', 1),
          ('countashes', 1), ('countcharocal', 1), ('countbloodrune', 1)]

NEEDED_EVENTS = ['ContentAPI.getAttribute', 'setVarbit']

CLASS = 'content.region.desert.quest.deserttreasure.EblisDialogue'
QUEST = 'content.region.desert.quest.deserttreasure.DesertTreasure'
NPC = 1923
INDEX = 45            # DesertTreasure's index

REGISTER = {'op': 'register', 'class': CLASS}
TALK = {'op': 'openId', 'key': NPC, 'npc': 0}
START = [REGISTER, TALK]


def H(b):
    return {'op': 'handle', 'b': b}


def O(n):
    """Option n of an options interface: its button n + 1 (the first line is the title)."""
    return H(n + 1)


def C(n):
    return [H(1)] * n


def case(name, actions, sweep=None, stage=0, registered=True, attrs=None, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', [NPC])
    out.setdefault('unstackable', UNSTACKABLE)
    out.setdefault('stackable', STACKABLE)
    # DesertTreasure.updateVarps (from setQuestStage) asks whether the ring of visibility (4657, the ring slot) is worn.
    out.setdefault('equipSlots', {'4657': 12})
    out.setdefault('worn', {})
    out['questClasses'] = [QUEST] if registered else []
    out['questStages'] = {str(INDEX): stage}
    if attrs:
        out['attrs'] = attrs
    return out, sweep


def walk(name, actions, depth, swept=(), **kw):
    """`actions`, then Continue up to `depth` times: one case per prefix (the last a Continue past the end); the
    prefixes whose Continue count is in `swept` sweep their last action."""
    for n in range(depth + 1):
        path = actions + C(n)
        yield case(f'{name}: {n} continues', path, len(path) - 1 if n in swept else None, **kw)


def cases():
    ALL = {P + k: n for k, n in COUNTS}
    for s in (0, 4):
        yield from walk(f'stage {s}', START, 1, (0, 1) if s == 0 else (), stage=s)
    for s in (5, 6):
        yield from walk(f'stage {s}', START, 5, (4, 5), stage=s)
    menu = START + C(5)
    yield from walk('hostile', menu + [O(1)], 2, (2,), stage=5)
    hostile = menu + [O(1)] + C(2)
    yield from walk('hostile: the story', hostile + [O(1)], 17, (17,), stage=5)
    yield from walk('hostile: no story', hostile + [O(2)], 6, (6,), stage=5)
    yield from walk('treasure', menu + [O(2)], 3, (3,), stage=5)
    yield from walk('fortress', menu + [O(3)], 3, (3,), stage=5)
    yield from walk('stage 5: nothing (option 4)', menu + [O(4)], 2, (2,), stage=5)
    yield from walk('stage 6: nothing (option 5)', menu + [O(5)], 2, (2,), stage=6)
    yield from walk('stage 6: the diamonds', menu + [O(4)], 20, (0, 20), stage=6)
    yield case('stage 6: the diamonds, a female player', menu + [O(4)] + C(2), len(menu) + 2, stage=6, male=False)
    willing = menu + [O(4)] + C(20)
    yield from walk('the diamonds: no', willing + [O(2)], 2, (2,), stage=6)
    yield from walk('the diamonds: yes', willing + [O(1)], 11, (11,), stage=6)
    understood = willing + [O(1)] + C(11)
    yield from walk('yes: I will go', understood + [O(1)], 1, (0, 1), stage=6)
    yield from walk('yes: repeat', understood + [O(2)], 3, (2, 3), stage=6)
    yield case('yes: I will go, unregistered', understood + [O(1), H(1)], None, stage=6, registered=False)
    yield case('stage 6 menu: an unlisted button', menu + [H(9)], len(menu), stage=6)
    yield case('the ingredients menu: an unlisted button', understood + [H(9)], len(understood), stage=6)
    # Stage 7: the ingredients.
    yield from walk('stage 7 all given', START, 3, (0, 3), stage=7, attrs=ALL)
    yield from walk('stage 7 none given', START, 3, (0, 1, 2, 3), stage=7)
    for k, n in COUNTS:
        short = dict(ALL)
        short[P + k] = n - 1
        yield case(f'stage 7 one {k} short', START + C(2), 2, stage=7, attrs=short)
    over = {P + k: n + 3 for k, n in COUNTS}
    yield case('stage 7 over-given', START + C(1), 1, stage=7, attrs=over)
    yield case('stage 7 a stored non-integer', START, 1, stage=7, attrs={P + 'countmagiclogs': True})
    for s in (8, 10, 100):
        yield from walk(f'stage {s}', START, 1, (0, 1) if s != 10 else (), stage=s)
    for s in (11, 99, -1):
        yield case(f'stage {s}: no clause', START + C(1), 1, stage=s)
    yield case('opened with nothing', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': []}], 1)
