"""Cases for student-purple-dialogue: what the original StudentPurpleDialogue (and the StudentPurpleDialogueFile it opens) does,
recorded by oracle/student-purple-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, `inventory`, `attrs`, ...) plus the quest
kit's `questClasses` (TheDigSite, registered through ClassScanner's QUEST branch) and `questStages`. Actions:
`register` (the dialogue), `openId` (Talk-to), `openArgs`, `handle` (Continue).
"""

ITEMS = {'teddy': 673, 'opal': 1609, 'uncut': 1625}
UNSTACKABLE = list(ITEMS.values())
STACKABLE = []

NEEDED_EVENTS = ['ContentAPI.removeItem', 'ContentAPI.inInventory', 'ContentAPI.setAttribute']

CLASS = 'content.region.misthalin.digsite.quest.thedigsite.StudentPurpleDialogue'
QUEST = 'content.region.misthalin.digsite.quest.thedigsite.TheDigSite'
NPC = 617
INDEX = 47            # TheDigSite's index

REGISTER = {'op': 'register', 'class': CLASS}
TALK = {'op': 'openId', 'key': NPC, 'npc': 0}
START = [REGISTER, TALK]
P = '/save:quest:thedigsite-student'


def H(b):
    return {'op': 'handle', 'b': b}


def C(n):
    return [H(1)] * n


def case(name, actions, sweep=None, stage=0, registered=True, attrs=None, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', [NPC])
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
    for s in (0, 1, 2, 14, 99, -1):
        yield from walk(f'stage {s}: the fallback', 6, (0, 5, 6) if s == 0 else (), stage=s)
    for s in (6, 7, 8, 9, 10, 11, 12, 13, 100):
        yield from walk(f'stage {s}', 2, (0, 1, 2) if s == 6 else (), stage=s)
    yield case('unregistered: stage 4', START + C(6), None, stage=4, registered=False)
    yield case('opened with nothing', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': []}], 1)
    T3 = {P + 'purpleexam3talked': True}
    yield from walk('stage 5', 10, (8, 9, 10), stage=5)
    yield from walk('stage 5, talked, no opal', 5, (0, 4, 5), stage=5, attrs=T3)
    yield from walk('stage 5, talked, an opal', 6, (0, 1, 2, 5, 6), stage=5, attrs=T3, **held('opal'))
    yield from walk('stage 5, talked, an uncut opal', 6, (2,), stage=5, attrs=T3, **held('uncut'))
    yield case('stage 5, talked, both opals', START + C(6), 2, stage=5, attrs=T3, **held('opal', 'uncut'))
    yield from walk('stage 5, the answer', 7, (5, 6, 7), stage=5, attrs={P + 'purplexam3obtainanswer': True})
    yield case('stage 5, talked and the answer', START + C(7), None, stage=5,
               attrs=dict(T3, **{P + 'purplexam3obtainanswer': True}), **held('opal'))
    yield case('stage 4, talked about the opal', START + C(7), None, stage=4, attrs=T3, **held('opal'))
    yield from walk('stage 4', 7, (5, 6, 7), stage=4)
    yield from walk('stage 3', 9, (7, 8, 9), stage=3)
    T1 = {P + 'purpleexam1talked': True}
    yield from walk('stage 3, talked, no teddy', 4, (0, 3, 4), stage=3, attrs=T1)
    yield from walk('stage 3, talked, the teddy', 6, (0, 1, 2, 5, 6), stage=3, attrs=T1, **held('teddy'))
    yield from walk('stage 3, the answer', 7, (5, 6, 7), stage=3, attrs={P + 'purplexam1obtainanswer': True})
    yield case('stage 3, talked and the answer', START + C(7), None, stage=3,
               attrs=dict(T1, **{P + 'purplexam1obtainanswer': True}), **held('teddy'))
    yield case('stage 5, talked about the teddy', START + C(9), None, stage=5, attrs=T1, **held('teddy'))
