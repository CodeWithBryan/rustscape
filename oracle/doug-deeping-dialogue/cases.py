"""Cases for doug-deeping-dialogue: what the original DougDeepingDialogue (and the file it opens) does, recorded by
oracle/doug-deeping-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, `inventory`, `attrs`, ...) plus the quest
kit's `questClasses` (TheDigSite, registered through ClassScanner's QUEST branch) and `questStages`. Actions:
`register` (the dialogue), `openId` (Talk-to), `openArgs`, `handle` (Continue; an option is its button).
"""

ITEMS = {'key': 709}
UNSTACKABLE = list(ITEMS.values())
STACKABLE = []

NEEDED_EVENTS = ['ContentAPI.addItemOrDrop', 'ContentAPI.inInventory']

CLASS = 'content.region.misthalin.digsite.quest.thedigsite.DougDeepingDialogue'
QUEST = 'content.region.misthalin.digsite.quest.thedigsite.TheDigSite'
NPCS = [614]
INDEX = 47            # TheDigSite's index

REGISTER = {'op': 'register', 'class': CLASS}
TALK = {'op': 'openId', 'key': NPCS[0], 'npc': 0}
START = [REGISTER, TALK]
P = '/save:quest:thedigsite-'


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
    out.setdefault('npcs', NPCS)
    out.setdefault('unstackable', UNSTACKABLE)
    out.setdefault('stackable', STACKABLE)
    out['questClasses'] = [QUEST] if registered else []
    out['questStages'] = {str(INDEX): stage}
    if attrs:
        out['attrs'] = attrs
    return out, sweep


def walk(name, depth, swept=(), actions=START, **kw):
    """`actions`, then Continue up to `depth` times: one case per prefix (the last a Continue past the end); the
    prefixes whose Continue count is in `swept` sweep their last action."""
    for n in range(depth + 1):
        path = actions + C(n)
        yield case(f'{name}: {n} continues', path, len(path) - 1 if n in swept else None, **kw)


def held(*names):
    return dict(inventory={str(ITEMS[n]): 1 for n in names})


def cases():
    yield case('opened with nothing', [REGISTER, {'op': 'openArgs', 'key': NPCS[0], 'args': []}], 1)
    yield from walk('the greeting', 2, (0, 2))
    menu = START + C(2)
    yield from walk('research', 2, (1, 2), menu + [O(1)])
    for n in (1, 2):
        yield from walk(f'research: option {n}', 2, (1, 2), menu + [O(1)] + C(2) + [O(n)])
    yield case('research: an unlisted button', menu + [O(1)] + C(2) + [H(9)], None)
    for n in (2, 3):
        yield from walk(f'option {n}', 2, (1, 2), menu + [O(n)])
    yield from walk('the rocks', 6, (1, 5, 6), menu + [O(4)])
    yield from walk('the rocks, the key held', 6, (5, 6), menu + [O(4)], **held('key'))
    yield case('the rocks, the key banked', menu + [O(4)] + C(6), None, bankItems={'709': 1})
    yield case('an unlisted button', menu + [H(9)], None)
    for s in (6, 100):
        yield case(f'stage {s}: the rocks', menu + [O(4)] + C(6), None, stage=s)
    yield case('unregistered', menu + [O(4)] + C(6), None, registered=False)
