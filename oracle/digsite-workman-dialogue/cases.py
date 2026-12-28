"""Cases for digsite-workman-dialogue: what the original DigsiteWorkmanDialogue (and the file it opens) does, recorded by
oracle/digsite-workman-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, `inventory`, `attrs`, ...) plus the quest
kit's `questClasses` (TheDigSite, registered through ClassScanner's QUEST branch) and `questStages`. Actions:
`register` (the dialogue), `openId` (Talk-to), `openArgs`, `handle` (Continue; an option is its button).
"""

ITEMS = {'letter': 696}
UNSTACKABLE = list(ITEMS.values())
STACKABLE = []

NEEDED_EVENTS = []

CLASS = 'content.region.misthalin.digsite.quest.thedigsite.DigsiteWorkmanDialogue'
QUEST = 'content.region.misthalin.digsite.quest.thedigsite.TheDigSite'
NPCS = [613, 4564, 4565]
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
    yield from walk('the greeting', 2, (0, 1, 2))
    menu = START + C(2)
    for n, depth in ((1, 3), (2, 1), (3, 4)):
        yield from walk(f'topic {n}', depth, (0, depth), menu + [O(n)])
    yield case('an unlisted button', menu + [H(9)], None)
    for i, npc in enumerate(NPCS[1:], 1):
        yield case(f'workman {npc}', [REGISTER, {'op': 'openId', 'key': npc, 'npc': i}] + C(2) + [O(3)] + C(4), None)
    for s in (7, 100):
        yield case(f'stage {s}', menu + [O(1)] + C(3), None, stage=s, **held('letter'))
