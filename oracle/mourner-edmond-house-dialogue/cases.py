"""Cases for mourner-edmond-house-dialogue: what the original MournerEdmondHouseDialogue does, recorded by oracle/mourner-edmond-house-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, `male`, `inventory`, `attrs`, ...) plus the
quest kit's `questClasses` (PlagueCity, registered through ClassScanner's QUEST branch) and `questStages`. Actions:
`register` (the dialogue), `openId` (Talk-to), `handle` (Continue; an option is its button).
"""

CLASS = 'content.region.kandarin.ardougne.quest.plaguecity.dialogue.mourners.MournerEdmondHouseDialogue'
QUEST = 'content.region.kandarin.ardougne.quest.plaguecity.PlagueCity'
NPC = 718
INDEX = 98            # PlagueCity's index

NEEDED_EVENTS = []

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
    yield from walk('stage 0', 0, 6, 2)
    yield from walk('stage 1', 1, 2, 1)
    menu = START + C(2)
    for n in range(7):
        yield case(f'stage 1: who are you: {n}', menu + [O(1)] + C(n), len(menu) + n if n == 2 else None, stage=1)
    yield case('stage 1: just being polite', menu + [O(2)] + C(2), len(menu) + 1, stage=1)
    yield from walk('stage 2', 2, 4, 3)
    menu = START + C(4)
    for k in (1, 2, 3):
        for n in range(7):
            yield case(f'stage 2: topic {k}: {n}', menu + [O(k)] + C(n), len(menu) + n if n == 2 else None, stage=2)
    yield from walk('stage 3', 3, 8, 4)
    yield from walk('stage 4', 4, 7, 3)
    for stage in (5, 17, 99, 100):
        yield from walk(f'stage {stage}', stage, 6, 2 if stage == 5 else None)
