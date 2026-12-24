"""Cases for milli-rehnison-dialogue: what the original MilliRehnisonDialogue does, recorded by oracle/milli-rehnison-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, `male`, `inventory`, `attrs`, ...) plus the
quest kit's `questClasses` (PlagueCity, registered through ClassScanner's QUEST branch) and `questStages`. Actions:
`register` (the dialogue), `openId` (Talk-to), `handle` (Continue; an option is its button).
"""

CLASS = 'content.region.kandarin.ardougne.quest.plaguecity.dialogue.MilliRehnisonDialogue'
QUEST = 'content.region.kandarin.ardougne.quest.plaguecity.PlagueCity'
NPC = 724
INDEX = 98            # PlagueCity's index

NEEDED_EVENTS = ['setVarp']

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
    yield case('the quest unregistered', START + C(3), 1, registered=False)
    yield from walk('stage 0', 0, 3, 1)
    yield from walk('stage 8', 8, 2)
    yield from walk('stage 9', 9, 4, 2)
    yield from walk('stage 10', 10, 3, 1)
    yield from walk('stage 50', 50, 3)
    yield from walk('stage 98', 98, 3)
    yield from walk('stage 99', 99, 3, 1)
    yield from walk('stage 100', 100, 3)
    yield from walk('stage 101', 101, 2)
