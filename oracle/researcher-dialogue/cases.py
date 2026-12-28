"""Cases for researcher-dialogue: what the original ResearcherDialogue does, recorded by
oracle/researcher-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, `inventory`, `attrs`, ...) plus the quest
kit's `questClasses` (TheDigSite, registered through ClassScanner's QUEST branch) and `questStages`. Actions:
`register` (the dialogue), `openId` (Talk-to), `openArgs`, `handle` (Continue; an option is its button).
"""

ITEMS = {}
UNSTACKABLE = list(ITEMS.values())
STACKABLE = []

NEEDED_EVENTS = []

CLASS = 'content.region.misthalin.digsite.dialogue.ResearcherDialogue'
QUEST = 'content.region.misthalin.digsite.quest.thedigsite.TheDigSite'
NPCS = [4568]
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


def cases():
    yield case('opened with nothing', [REGISTER, {'op': 'openArgs', 'key': NPCS[0], 'args': []}], 1)
    for s in (0, 1, 99, 100):
        yield from walk(f'stage {s}', 4, (0, 1, 2, 3), stage=s)
    yield from walk('unregistered', 4, (0, 3), registered=False)
    yield case('a button', START + [H(3)], 2)
