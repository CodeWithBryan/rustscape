"""Cases for bandit-dialogue: what the original BanditDialogue (and the BanditDialogueFile it opens) does, recorded by
oracle/bandit-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, `attrs`, `inventory`, ...) plus the quest
kit's `questClasses` (DesertTreasure) and `questStages`. Actions: `register` (the dialogue), `openId` (Talk-to),
`openArgs`, `handle` (Continue; an option is its button).
"""

UNSTACKABLE = []
STACKABLE = []
B = '/save:quest:deserttreasure-'

NEEDED_EVENTS = ['kotlinRandomRange']

CLASS = 'content.region.desert.bandits.handlers.BanditDialogue'
QUEST = 'content.region.desert.quest.deserttreasure.DesertTreasure'
NPC = 1926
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
    for s in (0, 16, 99):
        yield from walk(f'stage {s}', START, 1, (0, 1), stage=s)
    yield from walk('stage 100', START, 1, (0, 1), stage=100)
    yield case('stage 100, a female player', START, 1, stage=100, male=False)
    for draw in range(5):
        yield from walk(f'stage 5 draw {draw}', START, 3, (1, 2, 3), stage=5, kdraws=[draw])
    yield case('stage 9 draw 0, a female player', START + C(2), 2, stage=9, kdraws=[0], male=False)
    for s in (1, 15):
        yield case(f'stage {s} draw 4', START + C(2), None, stage=s, kdraws=[4])

    for s in (-1, 101):  # no clause names these
        yield case(f'stage {s}: no clause', START + C(1), 1, stage=s)
    yield case('unregistered', START + C(1), 1, stage=9, registered=False)
    yield case('opened with nothing', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': []}], 1)
    yield case('opened without an npc', [REGISTER, {'op': 'openId', 'key': NPC}], 1, stage=9)
