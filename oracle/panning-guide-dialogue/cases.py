"""Cases for panning-guide-dialogue: what the original PanningGuideDialogue (and the file it opens) does, recorded by
oracle/panning-guide-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, `inventory`, `attrs`, ...) plus the quest
kit's `questClasses` (TheDigSite, registered through ClassScanner's QUEST branch) and `questStages`. Actions:
`register` (the dialogue), `openId` (Talk-to), `openArgs`, `handle` (Continue; an option is its button).
"""

ITEMS = {'tea': 712}
UNSTACKABLE = list(ITEMS.values())
STACKABLE = []

NEEDED_EVENTS = ['ContentAPI.removeItem', 'ContentAPI.inInventory', 'ContentAPI.setAttribute']

CLASS = 'content.region.misthalin.digsite.quest.thedigsite.PanningGuideDialogue'
QUEST = 'content.region.misthalin.digsite.quest.thedigsite.TheDigSite'
NPCS = [620]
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
    TEA = {P + 'panningguidetea': True}
    yield from walk('no tea', 8, (0, 6, 7, 8))
    yield from walk('no tea, the cup held', 8, (6, 7, 8), **held('tea'))
    yield case('no tea, two cups', START + C(8), 7, inventory={'712': 2})
    yield case('no tea, the cup banked', START + C(8), None, bankItems={'712': 1})
    yield from walk('the tea given', 5, (0, 4, 5), attrs=TEA)
    menu = START + C(5)
    yield from walk('the tea given: the tools', 12, (1, 11, 12), menu + [O(1)], attrs=TEA)
    yield from walk('the tea given: thanks', 1, (0, 1), menu + [O(2)], attrs=TEA)
    yield case('the tea given: an unlisted button', menu + [H(9)], None, attrs=TEA)
    yield case('the tea given, the cup held', START + C(5), None, attrs=TEA, **held('tea'))
    yield case('a mistyped tea attribute', START + C(1), None, attrs={P + 'panningguidetea': 1})
    yield case('unregistered', START + C(8), None, registered=False, **held('tea'))
