"""Cases for edmond-dialogue: what the original EdmondDialogue does, recorded by oracle/edmond-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, `male`, `inventory`, `attrs`, ...) plus the
quest kit's `questClasses` (PlagueCity, registered through ClassScanner's QUEST branch) and `questStages`. Actions:
`register` (the dialogue), `openId` (Talk-to), `handle` (Continue; an option is its button).
"""

CLASS = 'content.region.kandarin.ardougne.quest.plaguecity.dialogue.EdmondDialogue'
QUEST = 'content.region.kandarin.ardougne.quest.plaguecity.PlagueCity'
NPC = 3213
INDEX = 98            # PlagueCity's index

NEEDED_EVENTS = ['ContentAPI.inEquipment', 'ContentAPI.inInventory', 'UndergroundCutscene.start', 'ContentAPI.hasAnItem', 'ContentAPI.addItemOrDrop', 'setVarp', 'getAttribute']

REGISTER = {'op': 'register', 'class': CLASS}
TALK = {'op': 'openId', 'key': NPC, 'npc': 0}


def H(b):
    return {'op': 'handle', 'b': b}


def O(n):
    """Option n of an options interface: its button n + 1 (the first line is the title)."""
    return H(n + 1)


def C(n):
    return [H(1)] * n


def case(name, actions, sweep=None, stage=0, registered=True, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', [NPC])
    out['questClasses'] = [QUEST] if registered else []
    out['questStages'] = {str(INDEX): stage}
    return out, sweep


START = [REGISTER, TALK]


def walk(name, stage, depth, sweep_at=None, **world):
    """Talk at `stage`, then Continue `depth` times: one case per prefix, the last a Continue past the end. A prefix
    of length `sweep_at` (Continues) is swept."""
    for n in range(depth + 1):
        sweep = len(START) + n - 1 if n == sweep_at else None
        yield case(f'{name}: {n} continues', START + C(n), sweep, stage=stage, **world)


def cases():
    MASK = dict(equipSlots={'1506': 0}, worn={})
    ITEMS = dict(unstackable=[1505, 2126, 1506], **MASK)

    def last(name, actions, swept=True, **kw):
        return case(name, actions, len(actions) - 1 if swept else None, **kw)

    yield case('the quest unregistered', START + C(2), 1, registered=False, **MASK)
    # Stage 0: the quest offered.
    yield last('stage 0 hello', START + C(3), **MASK)
    menu = START + C(4)
    yield last('stage 0 good luck', menu + [O(2), H(1)], **MASK)
    happened = menu + [O(1), H(1), H(1)]
    yield last('stage 0 what happened', happened, **MASK)
    yield last('stage 0 an unlisted button', menu + [H(7), H(1)], False, **MASK)
    yield last('stage 0 have to go', happened + [H(1), O(3), H(1)], False, **MASK)
    yield last('stage 0 the plague', happened + [H(1), O(1), H(1), H(1)], **MASK)
    yield last('stage 0 an unlisted second button', happened + [H(1), H(9), H(1)], False, **MASK)
    helping = happened + [H(1), O(2), H(1)]
    for n in range(7):
        yield last(f'stage 0 help: {n} continues', helping + C(n), n in (0, 6), **MASK)
    yield last('stage 0 help: past the end', helping + C(7), False, **MASK)
    yield from walk('tunnel Edmond stage 0', 0, 2, None, npcs=[3214], **MASK)
    # Stage 1: the dwellberries.
    yield from walk('stage 1 no berries', 1, 5, 2, **MASK)
    yield from walk('stage 1 berries', 1, 4, 2, inventory={'2126': 1}, **MASK)
    # Stage 2: the gas mask, worn or carried, or neither.
    yield from walk('stage 2 mask carried', 2, 4, 3, inventory={'1506': 1}, **MASK)
    yield from walk('stage 2 mask worn', 2, 2, None, equipSlots={'1506': 0}, worn={'0': [1506, 1]})
    yield from walk('stage 2 no mask', 2, 2, 1, **MASK)
    # Stage 3: the soil.
    yield from walk('stage 3 dug', 3, 3, 1, attrs={'/save:elena:dig': True}, **MASK)
    for uses in (0, 1, 2, 3, 4):
        yield from walk(f'stage 3 {uses} buckets', 3, 3, 2 if uses in (0, 3) else None,
                        attrs={'/save:elena:bucket': uses}, **MASK)
    yield case('stage 3 no attributes', START + C(3), 2, stage=3, **MASK)
    yield case('stage 3 dig an Int', START + C(2), 1, stage=3, attrs={'/save:elena:dig': 1}, **MASK)
    yield case('stage 3 bucket a Boolean', START + C(2), 2, stage=3, attrs={'/save:elena:bucket': True}, **MASK)
    for s in (4, 5):
        yield from walk(f'stage {s}', s, 2, 1, **MASK)
    yield from walk('stage 6', 6, 3, 2, **MASK)
    for s in (7, 8, 9, 50, 98):
        yield from walk(f'stage {s}', s, 4, 1 if s in (7, 8, 9) else None, **MASK)
    # Stage 99: the reward.
    yield from walk('stage 99', 99, 5, 4, questRandom=[0], **ITEMS)
    yield case('stage 99 full', START + C(4), 4, stage=99, room=0, questRandom=[2], **ITEMS)
    # Stage 100: a spare scroll.
    yield from walk('stage 100 none', 100, 1, 0, **ITEMS)
    yield last('stage 100 no problem', START + [H(1), O(2), H(1)], False, stage=100, **ITEMS)
    yield last('stage 100 a scroll', START + [H(1), O(1), H(1)], stage=100, **ITEMS)
    yield last('stage 100 a scroll, no room', START + [H(1), O(1), H(1)], stage=100, room=0, **ITEMS)
    yield last('stage 100 a scroll, past the end', START + [H(1), O(1), H(1), H(1)], False, stage=100, **ITEMS)
    yield from walk('stage 100 taught', 100, 2, 1, attrs={'/save:Ardougne:teleport': True}, **ITEMS)
    yield from walk('stage 100 scroll held', 100, 2, 1, inventory={'1505': 1}, **ITEMS)
    yield from walk('stage 101', 101, 2, None, **MASK)
