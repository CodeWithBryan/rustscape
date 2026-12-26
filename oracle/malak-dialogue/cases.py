"""Cases for malak-dialogue: what the original MalakDialogue (and the MalakDialogueFile it opens) does,
recorded by oracle/malak-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, ...) plus the quest kit's `questClasses`
(DesertTreasure) and `questStages`. Actions: `register` (the dialogue), `openId` (Talk-to), `openArgs`, `handle`
(Continue).
"""

UNSTACKABLE = [4658, 4659, 4660, 4661, 4670]
B = '/save:quest:deserttreasure-bloodstage'
STACKABLE = []

NEEDED_EVENTS = ['ContentAPI.getAttribute', 'apiMessage', 'manualHit', 'ContentAPI.animate', 'ContentAPI.removeItem',
                 'ContentAPI.addItemOrDrop']

CLASS = 'content.region.desert.quest.deserttreasure.MalakDialogue'
QUEST = 'content.region.desert.quest.deserttreasure.DesertTreasure'
NPC = 1920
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
    for s in (0, 8):
        yield from walk(f'stage {s}', START, 1, (0, 1), stage=s)
    for s in (10, 13, 100):
        yield from walk(f'stage {s}', START, 1, (0, 1), stage=s)
    for s in (-1, 14, 99):
        yield case(f'stage {s}: no clause', START + C(1), 1, stage=s)
    yield case('unregistered', START + C(1), 1, stage=9, registered=False)
    yield case('opened with nothing', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': []}], 1)
    yield case('opened without an npc', [REGISTER, {'op': 'openId', 'key': NPC}], 1, stage=9)
    # Stage 9, blood sub-stage 0 (and 1, the same branch): the reasons.
    for sub in (None, 1):
        attrs = {B: sub} if sub is not None else None
        tag = 'sub 0' if sub is None else 'sub 1'
        yield from walk(f'{tag}', START, 2, (0, 2), stage=9, attrs=attrs)
    menu = START + C(2)
    for n, depth in ((1, 5), (2, 4), (3, 5), (4, 4)):
        yield from walk(f'reason {n}', menu + [O(n)], depth, (depth,), stage=9)
    yield case('reasons menu: an unlisted button', menu + [H(9)], len(menu), stage=9)
    yield from walk('the diamond', menu + [O(5)], 14, (10, 11, 14), stage=9)
    yield from walk('the diamond, sub 1', menu + [O(5)], 11, (11,), stage=9, attrs={B: 1})
    agree = menu + [O(5)] + C(11)
    yield case('agree menu: an unlisted button', agree + [H(9)], len(agree), stage=9)
    yield from walk('agree: no', agree + [O(2)], 3, (0, 3), stage=9)
    yield from walk('agree: yes', agree + [O(1)], 4, (0, 4), stage=9)
    yield case('agree: yes, sub 2 already', agree + [O(1)], len(agree), stage=9, attrs={B: 1})
    questions = agree + [O(1)] + C(3)
    for n, depth in ((1, 11), (2, 8), (3, 13), (4, 2)):
        yield from walk(f'question {n}', questions + [O(n)], depth, (depth,), stage=9, attrs={B: 1})
    yield case('questions menu: an unlisted button', questions + [H(9)], len(questions), stage=9)
    # Sub-stage 2: the pot filled, or the reminders.
    for name, inv in (('silver pot', {'4658': 1}), ('blessed pot', {'4659': 1}),
                      ('both pots', {'4658': 1, '4659': 1})):
        yield from walk(f'sub 2 {name}', START, 7, (1, 2, 7), stage=9, attrs={B: 2}, inventory=inv)
    yield case('sub 2 blessed pot, removal refused', START + C(1), 1, stage=9, attrs={B: 2},
               inventory={'4659': 1}, bank={'remove': False})
    yield case('sub 2 silver pot, a full inventory', START + C(1), 1, stage=9, attrs={B: 2},
               inventory={'4658': 1, **{str(1000 + i): 1 for i in range(27)}},
               unstackable=UNSTACKABLE + [1000 + i for i in range(27)])
    yield from walk('sub 2 no pot', START, 1, (0, 1), stage=9, attrs={B: 2})
    none = START + C(1)
    for n, depth in ((1, 6), (2, 4), (3, 2)):
        yield from walk(f'sub 2 no pot: option {n}', none + [O(n)], depth, (depth,), stage=9, attrs={B: 2})
    yield case('sub 2 no pot menu: an unlisted button', none + [H(9)], len(none), stage=9, attrs={B: 2})
    # Sub-stage 3: the diamond; 100: given again when lost.
    yield from walk('sub 3', START, 6, (1, 2, 6), stage=9, attrs={B: 3})
    yield from walk('sub 100 lost', START, 2, (0, 1, 2), stage=9, attrs={B: 100})
    yield from walk('sub 100 held', START, 1, (0, 1), stage=9, attrs={B: 100}, inventory={'4670': 1})
    for sub in (4, 50, -1):
        yield case(f'sub {sub}: no value', START + C(1), 1, stage=9, attrs={B: sub})
    yield case('a stored non-integer sub-stage', START, 1, stage=9, attrs={B: True})
