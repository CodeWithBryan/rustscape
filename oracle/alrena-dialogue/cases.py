"""Cases for alrena-dialogue: what the original AlrenaDialogue does, recorded by oracle/alrena-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, `male`, `inventory`, `attrs`, ...) plus the
quest kit's `questClasses` (PlagueCity, registered through ClassScanner's QUEST branch) and `questStages`. Actions:
`register` (the dialogue), `openId` (Talk-to), `handle` (Continue; an option is its button).
"""

CLASS = 'content.region.kandarin.ardougne.quest.plaguecity.dialogue.AlrenaDialogue'
QUEST = 'content.region.kandarin.ardougne.quest.plaguecity.PlagueCity'
NPC = 710
INDEX = 98            # PlagueCity's index

NEEDED_EVENTS = ['ContentAPI.inInventory', 'ContentAPI.inEquipment', 'ContentAPI.removeItem', 'ContentAPI.addItem', 'setVarp', 'getAttribute']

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
    yield case('the quest unregistered', START + C(4), 1, registered=False)
    MASK = dict(equipSlots={'1506': 0}, worn={'0': [1506, 1]})
    NOMASK = dict(equipSlots={'1506': 0}, worn={})
    ITEMS = dict(unstackable=[2126, 1506, 233])
    yield from walk('stage 0', 0, 4, 1)
    yield from walk('stage 1 no berries', 1, 4, 2, **ITEMS)
    yield from walk('stage 1 berries', 1, 9, None, inventory={'2126': 1}, **ITEMS)
    yield case('stage 1 berries: given', START + C(3), 4, stage=1, inventory={'2126': 1}, **ITEMS)
    yield case('stage 1 berries: crushed', START + C(4), 5, stage=1, inventory={'2126': 1}, **ITEMS)
    yield case('stage 1 berries: the mask', START + C(6), 7, stage=1, inventory={'2126': 1}, **ITEMS)
    yield case('stage 1 berries: the mask, no room', START + C(7), 7, stage=1, inventory={'2126': 1}, room=0, **ITEMS)
    yield case('stage 1 berries: spare mask', START + C(7), 8, stage=1, inventory={'2126': 1}, **ITEMS)
    yield from walk('stage 2', 2, 3, 1)
    yield from walk('stage 3', 3, 5, 1)
    yield from walk('stage 3 one bucket', 3, 3, 1, attrs={'/save:elena:bucket': 1})
    yield from walk('stage 3 two buckets', 3, 3, None, attrs={'/save:elena:bucket': 2})
    yield case('stage 3 a boolean bucket', START + C(1), 2, stage=3, attrs={'/save:elena:bucket': True})
    yield from walk('stage 4', 4, 5, 1)
    yield from walk('stage 5 mask worn', 5, 6, 5, **MASK)
    yield from walk('stage 5 no mask', 5, 6, 5, **NOMASK)
    for s in (6, 7):
        yield from walk(f'stage {s} mask worn', s, 5, 4 if s == 6 else None, **MASK)
        yield from walk(f'stage {s} no mask', s, 6, 4 if s == 6 else None, **NOMASK)
    for s in (8, 14):
        yield from walk(f'stage {s}', s, 6, 1 if s == 8 else None)
    yield from walk('stage 15', 15, 9, 7, **ITEMS)
    yield case('stage 15: pestle, no room', START + C(7), 7, stage=15, room=0, **ITEMS)
    for s in (16, 98):
        yield from walk(f'stage {s}', s, 5, 1 if s == 16 else None)
    yield from walk('stage 99', 99, 2, 1)
    yield from walk('stage 100', 100, 2, 1)
    yield from walk('stage 101', 101, 2)
