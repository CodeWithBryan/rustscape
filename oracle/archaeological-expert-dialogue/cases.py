"""Cases for archaeological-expert-dialogue: what the original ArchaeologicalExpertDialogue (and the
ArchaeologicalExpertDialogueFile it opens) does, recorded by oracle/archaeological-expert-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, `inventory`, ...) plus the quest kit's
`questClasses` (DesertTreasure, registered through ClassScanner's QUEST branch) and `questStages`. Actions:
`register` (the dialogue), `openId` (Talk-to), `openArgs`, `handle` (Continue; an option is its button).
"""

ETCHINGS = 4654
TRANSLATION = 4655
UNSTACKABLE = [ETCHINGS, TRANSLATION]
STACKABLE = []

NEEDED_EVENTS = ['ContentAPI.removeItem', 'ContentAPI.addItemOrDrop', 'ContentAPI.inInventory', 'setVarbit']

CLASS = 'content.region.misthalin.digsite.quest.thedigsite.ArchaeologicalExpertDialogue'
QUEST = 'content.region.desert.quest.deserttreasure.DesertTreasure'
NPC = 619
INDEX = 45            # DesertTreasure's index

REGISTER = {'op': 'register', 'class': CLASS}
TALK = {'op': 'openId', 'key': NPC, 'npc': 0}
START = [REGISTER, TALK]


def H(b):
    return {'op': 'handle', 'b': b}


def O(n):
    """Option n of an options interface: its button n + 1 (the first line is the title)."""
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
    ETCH = dict(inventory={str(ETCHINGS): 1})
    yield from walk('stage 1', START, 13, (5, 12, 13), stage=1, **ETCH)
    yield from walk('stage 1 without the etchings', START, 6, (5, 6), stage=1)
    yield from walk('stage 2', START, 4, (0, 3, 4), stage=2)
    yield from walk('stage 3 held', START, 3, (0, 3), stage=3, inventory={str(TRANSLATION): 1})
    yield case('stage 3 held, a female player', START + C(2), 3, stage=3, inventory={str(TRANSLATION): 1},
               male=False)
    yield from walk('stage 3 lost', START, 2, (0, 1, 2), stage=3)
    for s in (4, 9, 15, 100):
        yield from walk(f'stage {s}', START, 2, (0, 2) if s == 4 else (), stage=s)
    yield from walk('stage 0: the fallback', START, 4, (0, 4))
    menu = START + C(4)
    for n, depth in ((1, 2), (2, 2), (3, 2), (4, 7)):
        yield from walk(f'the fallback: option {n}', menu + [O(n)], depth, (1, depth))
    yield case('the fallback: an unlisted button', menu + [H(9)], len(menu))
    for s in (16, 99, -1):
        yield case(f'stage {s}: the fallback', START, 1, stage=s)
    yield case('unregistered: stage 1', START + C(13), None, stage=1, registered=False, **ETCH)
    yield case('opened with nothing', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': []}], 1)
