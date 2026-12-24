"""Cases for jethick-dialogue: what the original JethickDialogue does, recorded by oracle/jethick-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, `male`, `inventory`, `attrs`, ...) plus the
quest kit's `questClasses` (PlagueCity, registered through ClassScanner's QUEST branch) and `questStages`. Actions:
`register` (the dialogue), `openId` (Talk-to), `handle` (Continue; an option is its button).
"""

CLASS = 'content.region.kandarin.ardougne.quest.plaguecity.dialogue.JethickDialogue'
QUEST = 'content.region.kandarin.ardougne.quest.plaguecity.PlagueCity'
NPC = 725
INDEX = 98            # PlagueCity's index

NEEDED_EVENTS = ['ContentAPI.freeSlots', 'ContentAPI.inInventory', 'ContentAPI.addItem']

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
    yield case('the quest unregistered', START + C(2), 1, registered=False)
    for s in (0, 1):
        yield from walk(f'stage {s}', s, 3, 1 if s == 1 else None)
    for s in (2, 6):
        yield from walk(f'stage {s}', s, 2)
    yield from walk('stage 10', 10, 4, 1)
    yield from walk('stage 11', 11, 4)
    yield from walk('stage 12', 12, 2, 0)
    yield from walk('stage 100', 100, 2)
    for s in (7, 8, 9):
        yield case(f'stage {s}: in charge', START + [H(1), O(2), H(1)], 3 if s == 7 else None, stage=s)
        yield case(f'stage {s}: no picture', START + [H(1), O(1), H(1), H(1), H(1), H(1)], 5 if s == 7 else None, stage=s)
    yield case('stage 7: an unlisted button', START + [H(1), H(5), H(1)], stage=7)
    PIC = dict(inventory={'1510': 1}, unstackable=[1509, 1510])
    pic = START + [H(1), O(1), H(1), H(1)]
    yield case('picture shown', pic, 5, stage=8, **PIC)
    yield case('picture: the story', pic + [H(1)] * 3, 8, stage=8, **PIC)
    yield case('picture: no time', pic + [H(1)] * 4 + [O(2), H(1)], 10, stage=8, **PIC)
    yield case('picture: an unlisted button', pic + [H(1)] * 4 + [H(9), H(1)], stage=8, **PIC)
    for free in (0, 1, 27):
        yield case(f'the book, {free} free', pic + [H(1)] * 4 + [O(1), H(1), H(1)], 10, stage=9, freeSlots=free, **PIC)
    yield case('the book, add fails', pic + [H(1)] * 4 + [O(1), H(1)], 10, stage=9, freeSlots=3, room=0, **PIC)
    yield case('the book, counted slots', pic + [H(1)] * 4 + [O(1), H(1)], None, stage=9, **PIC)
