"""Cases for mother-troll-dialogue: what the original MotherTrollDialogue (and the MotherTrollDialogueFile it opens) does, recorded by
oracle/mother-troll-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, `attrs`, `inventory`, ...) plus the quest
kit's `questClasses` (DesertTreasure) and `questStages`. Actions: `register` (the dialogue), `openId` (Talk-to),
`openArgs`, `handle` (Continue; an option is its button).
"""

UNSTACKABLE = [4671]
STACKABLE = []
B = '/save:quest:deserttreasure-'

NEEDED_EVENTS = ['ContentAPI.getAttribute', 'ContentAPI.getVarbit', 'ContentAPI.addItemOrDrop', 'queueScript']

CLASS = 'content.region.desert.quest.deserttreasure.MotherTrollDialogue'
QUEST = 'content.region.desert.quest.deserttreasure.DesertTreasure'
NPC = 1950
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
    I = B + 'icestage'
    both = {'380': 1, '381': 1}
    for name, vb in (('both freed', both), ('father freed', {'380': 1}), ('mother freed', {'381': 1}),
                     ('none freed', {})):
        yield from walk(f'sub 3 {name}', START, 15 if vb == both else 2, (0, 12, 13, 14) if vb == both else (0, 1),
                        stage=9, attrs={I: 3}, varbits=vb)
    yield case('sub 3 both freed, sub 4 already', START + C(13), None, stage=9, attrs={I: 3}, varbits=both)
    yield from walk('sub 4', START, 8, (0, 5, 6, 7), stage=9, attrs={I: 4}, varbits=both)
    yield case('sub 4, a full inventory', START + C(6), 6, stage=9, attrs={I: 4}, varbits=both,
               inventory={str(1000 + i): 1 for i in range(28)},
               unstackable=UNSTACKABLE + [1000 + i for i in range(28)])
    for sub, stage in ((5, 9), (100, 9), (0, 10), (100, 100)):
        yield from walk(f'stage {stage} sub {sub}', START, 2, (0, 1), stage=stage, attrs={I: sub}, varbits=both)
    for sub, stage in ((0, 9), (2, 9), (100, 8), (6, 0)):
        yield case(f'stage {stage} sub {sub}: nothing', START + C(1), 1, stage=stage, attrs={I: sub}, varbits=both)
    yield case('a stored non-integer sub-stage', START, 1, stage=9, attrs={I: True}, varbits=both)

    for s in (-1, 101):  # no clause names these
        yield case(f'stage {s}: no clause', START + C(1), 1, stage=s)
    yield case('unregistered', START + C(1), 1, stage=9, registered=False)
    yield case('opened with nothing', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': []}], 1)
    yield case('opened without an npc', [REGISTER, {'op': 'openId', 'key': NPC}], 1, stage=9)
