"""Cases for eblis-mirrors-dialogue: what the original EblisMirrorsDialogue (and the EblisMirrorsDialogueFile it opens)
does, recorded by oracle/eblis-mirrors-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, `inventory`, `attrs`, the bank's `remove` flag
that answers removeItem of an Item, ...) plus the quest kit's `questClasses` (DesertTreasure) and `questStages`.
Actions: `register` (the dialogue), `openId` (Talk-to), `openArgs`, `handle` (Continue; an option is its button).
"""

COINS = 995
STAFF = 4675
UNSTACKABLE = [STAFF]
STACKABLE = [COINS]
P = '/save:quest:deserttreasure-'
DIAMONDS = ['bloodstage', 'smokestage', 'icestage', 'shadowstage']

NEEDED_EVENTS = ['ContentAPI.getAttribute', 'ContentAPI.inInventory', 'removeItem', 'ContentAPI.addItemOrDrop',
                 'setVarbit']

CLASS = 'content.region.desert.quest.deserttreasure.EblisMirrorsDialogue'
QUEST = 'content.region.desert.quest.deserttreasure.DesertTreasure'
NPC = 1924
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
    ALL = {P + k: 100 for k in DIAMONDS}
    yield from walk('stage 8', START, 8, (0, 7, 8), stage=8)
    yield case('stage 8: the other Eblis', [REGISTER, {'op': 'openId', 'key': 1925, 'npc': 0}], 1, stage=8,
               npcs=[1925])
    yield case('stage 8: unregistered', START + C(8), None, stage=8, registered=False)
    for s in (9, 10):
        yield from walk(f'stage {s} all four', START, 9, (0, 9) if s == 9 else (), stage=s, attrs=ALL)
        yield from walk(f'stage {s} none', START, 8, (0, 8) if s == 9 else (), stage=s)
    for k in DIAMONDS:
        short = dict(ALL)
        short[P + k] = 99
        yield case(f'stage 9: {k} short', START, 1, stage=9, attrs=short)
    yield from walk('stage 100 staff held', START, 2, (0, 2), stage=100, inventory={str(STAFF): 1})
    yield from walk('stage 100', START, 9, (0, 9), stage=100)
    offer = START + C(9)
    RICH = dict(inventory={str(COINS): 80000}, bank={'remove': True})
    yield from walk('stage 100: yes', offer + [O(1)], 1, (0, 1), stage=100, **RICH)
    yield case('stage 100: yes, the removal refused', offer + [O(1), H(1)], len(offer) + 1, stage=100,
               inventory={str(COINS): 80000}, bank={'remove': False})
    yield from walk('stage 100: yes, too few coins', offer + [O(1)], 1, (0, 1), stage=100,
                    inventory={str(COINS): 79999})
    yield from walk('stage 100: no', offer + [O(2)], 2, (2,), stage=100)
    yield case('stage 100: an unlisted button', offer + [H(9)], len(offer), stage=100)
    for s in (0, 7, 11, -1):
        yield case(f'stage {s}: no clause', START + C(1), 1, stage=s)
    yield case('opened with nothing', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': []}], 1)
