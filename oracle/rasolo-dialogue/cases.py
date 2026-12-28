"""Cases for rasolo-dialogue: what the original RasoloDialogue (and the RasoloDialogueFile it opens) does, recorded by
oracle/rasolo-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, `attrs`, `inventory`, ...) plus the quest
kit's `questClasses` (DesertTreasure) and `questStages`. Actions: `register` (the dialogue), `openId` (Talk-to),
`openArgs`, `handle` (Continue; an option is its button).
"""

UNSTACKABLE = [4674, 4657]
STACKABLE = []
B = '/save:quest:deserttreasure-'

NEEDED_EVENTS = ['ContentAPI.getAttribute', 'ContentAPI.openNpcShop', 'ContentAPI.addItemOrDrop', 'ContentAPI.addItem', 'ContentAPI.removeItem']

CLASS = 'content.region.desert.quest.deserttreasure.RasoloDialogue'
QUEST = 'content.region.desert.quest.deserttreasure.DesertTreasure'
NPC = 1972
INDEX = 45            # DesertTreasure's index

REGISTER = {'op': 'register', 'class': CLASS}
TALK = {'op': 'openId', 'key': NPC, 'npc': 0}
START = [REGISTER, TALK]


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
    out.setdefault('stackable', STACKABLE)
    # DesertTreasure.updateVarps (from setQuestStage) asks whether the ring of visibility (4657, the ring slot) is worn.
    out.setdefault('equipSlots', {'4657': 12})
    out.setdefault('worn', {})
    # Quest.finish's jingle draw, which the native host answers from the case (the oracle's draw is unseeded).
    out.setdefault('questRandom', [0])
    out.setdefault('npcShops', [NPC])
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
    S = B + 'shadowstage'
    for s in (0, 8):
        yield from walk(f'stage {s}', START, 1, (0, 1), stage=s)
        yield case(f'stage {s} shop', START + C(1) + [O(1)], 3, stage=s)
        yield from walk(f'stage {s} no', START + C(1) + [O(2)], 2, (2,), stage=s)
    menu = START + C(1)
    yield from walk('sub 0', START, 1, (0, 1), stage=9)
    yield case('sub 0 shop', menu + [O(1)], 3, stage=9)
    yield from walk('sub 0 no', menu + [O(2)], 2, (2,), stage=9)
    yield from walk('sub 0 bargain', menu + [O(3)], 33, (0, 32, 33), stage=9)
    deal = menu + [O(3)] + C(32)
    yield from walk('bargain yes', deal + [O(1)], 1, (0, 1), stage=9)
    yield from walk('bargain no', deal + [O(2)], 2, (2,), stage=9)
    yield case('bargain menu: an unlisted button', deal + [H(9)], len(deal), stage=9)
    yield case('sub 0 menu: an unlisted button', menu + [H(9)], len(menu), stage=9)
    for sub in (1, 2):
        yield from walk(f'sub {sub}', START, 3, (0, 2, 3), stage=9, attrs={S: sub})
    yield from walk('sub 1 with the cross', START, 3, (1, 3), stage=9, attrs={S: 1}, inventory={'4674': 1})
    rem = START + C(2)
    for n, depth in ((1, 15), (2, 2), (3, 2)):
        yield from walk(f'sub 1 option {n}', rem + [O(n)], depth, (depth,), stage=9, attrs={S: 1})
    yield case('reminders: an unlisted button', rem + [H(9)], len(rem), stage=9, attrs={S: 1})
    yield from walk('sub 2 with the cross', START, 4, (0, 1, 3, 4), stage=9, attrs={S: 2}, inventory={'4674': 1})
    yield case('sub 2 with the cross, removal refused', START + C(3), 3, stage=9, attrs={S: 2},
               inventory={'4674': 1}, bank={'remove': False})
    yield from walk('sub 3 ring held', START, 3, (0, 3), stage=9, attrs={S: 3}, inventory={'4657': 1})
    yield from walk('sub 3 ring lost', START, 3, (0, 2, 3), stage=9, attrs={S: 3})
    for name, kw in (('sub 4', dict(stage=9, attrs={S: 4})), ('stage 10', dict(stage=10)),
                     ('stage 100 sub 100', dict(stage=100, attrs={S: 100}))):
        yield from walk(f'{name}', START, 1, (0, 1), **kw)
        yield case(f'{name} shop', START + C(1) + [O(1)], 3, **kw)
        yield from walk(f'{name} no', START + C(1) + [O(2)], 2, (2,), **kw)
        yield from walk(f'{name} lost ring', START + C(1) + [O(3)], 2, (2,), **kw)
        yield case(f'{name} ring held', START + C(1) + [O(3)], 3, inventory={'4657': 1}, **kw)
    for sub in (-1,):
        yield case(f'sub {sub}: nothing', START + C(1), 1, stage=9, attrs={S: sub})
    yield case('a stored non-integer sub-stage', START, 1, stage=9, attrs={S: True})

    for s in (-1, 101):  # no clause names these
        yield case(f'stage {s}: no clause', START + C(1), 1, stage=s)
    yield case('unregistered', START + C(1), 1, stage=9, registered=False)
    yield case('opened with nothing', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': []}], 1)
    yield case('opened without an npc', [REGISTER, {'op': 'openId', 'key': NPC}], 1, stage=9)
