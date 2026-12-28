"""Cases for ruantun-dialogue: what the original RuantunDialogue (and the RuantunDialogueFile it opens) does, recorded
by oracle/ruantun-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, `inventory`, ...) plus the quest kit's
`questClasses` (DesertTreasure) and `questStages`. Actions: `register` (the dialogue), `openId` (Talk-to), `openArgs`,
`handle` (Continue; an option is its button).
"""

UNSTACKABLE = [2355, 4658]
STACKABLE = []

NEEDED_EVENTS = ['ContentAPI.removeItem', 'ContentAPI.addItemOrDrop']

CLASS = 'content.region.desert.quest.deserttreasure.RuantunDialogue'
QUEST = 'content.region.desert.quest.deserttreasure.DesertTreasure'
NPC = 1916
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
        yield from walk(f'stage {s}', START, 2, (0, 1, 2), stage=s)
    menu = START + C(2)
    for n in (1, 2, 3):
        yield from walk(f'question {n}', menu + [O(n)], 3, (3,), stage=5)
    yield case('menu: an unlisted button', menu + [H(9)], len(menu), stage=5)
    for s in (9, 10, 100):
        yield from walk(f'stage {s} a silver bar', START, 6, (3, 4, 6), stage=s, inventory={'2355': 1})
        yield from walk(f'stage {s} no bar', START, 10, (3, 4, 10), stage=s)
    yield case('stage 9 two bars', START + C(5), 5, stage=9, inventory={'2355': 2})
    yield case('stage 9 a full inventory', START + C(5), 5, stage=9,
               inventory={'2355': 1, **{str(1000 + i): 1 for i in range(27)}},
               unstackable=UNSTACKABLE + [1000 + i for i in range(27)])
    for s in (-1, 11, 99):
        yield case(f'stage {s}: no clause', START + C(1), 1, stage=s)
    yield case('unregistered', START + C(1), 1, stage=9, registered=False)
    yield case('opened with nothing', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': []}], 1)
    yield case('opened without an npc', [REGISTER, {'op': 'openId', 'key': NPC}], 1, stage=9)
