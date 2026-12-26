"""Cases for mistag-dialogue: what the original MistagDialogue and MistagLTDialogue do, recorded by
oracle/mistag-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (`attrs`: mistag-greeted) plus the quest kit's
`questClasses` (LostTribe) and `questStages`. Actions: `register`, `openId` (Talk-to), `openArgs` (the bow's
greeting: open(2084, npc, "greeting")), `handle` (Continue; an option is its button).
"""

CLASS = 'content.region.misthalin.dorgeshuun.dialogue.MistagDialogue'
QUEST = 'content.region.misthalin.dorgeshuun.quest.thelosttribe.LostTribe'
NPC = 2084
TRIBE = 84

NEEDED_EVENTS = ['GoblinFollower.sendToLumbridge', 'LostTribeCutscene.start']

REGISTER = {'op': 'register', 'class': CLASS}
TALK = {'op': 'openId', 'key': NPC, 'npc': 0}
GREET = {'op': 'openArgs', 'key': NPC, 'args': [{'npc': 0}, 'greeting']}


def H(b):
    return {'op': 'handle', 'b': b}


def O(n):
    return H(n + 1)


def case(name, actions, sweep=None, tlt=45, greeted=None, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', [NPC])
    if greeted is not None:
        out['attrs'] = {'mistag-greeted': greeted}
    out['questClasses'] = [QUEST]
    out['questStages'] = {str(TRIBE): tlt}
    return out, sweep


def walk(name, start, depth, sweep_at=None, **world):
    for n in range(depth + 2):
        sweep = len(start) + n - 1 if n == sweep_at else None
        yield case(f'{name}: {n} continues', start + [H(1)] * n, sweep, **world)


def cases():
    talk = [REGISTER, TALK]
    greet = [REGISTER, GREET]
    yield from walk('not greeted', talk, 2, 0)
    yield from walk('not greeted at 50', talk, 1, None, tlt=50)
    yield from walk('the greeting at 45', greet, 8, 8)
    yield from walk('the greeting at 45, greeted', greet, 8, 0, greeted=True)
    for tlt in (0, 44, 46, 50, 100):
        yield from walk(f'the greeting at {tlt}', greet, 8, 8 if tlt == 46 else None, tlt=tlt)
    yield from walk('greeted at 45: the story', talk, 6, 6, greeted=True)
    yield from walk('greeted at 50: the treaty', talk, 5, 5, greeted=True, tlt=50)
    for tlt in (0, 46, 49, 100):
        yield case(f'greeted at {tlt}: hello', talk, 1, greeted=True, tlt=tlt)
        yield case(f'greeted at {tlt}: the options', talk + [H(1)], 2, greeted=True, tlt=tlt)
    menu = talk + [H(1)]
    yield from walk('may I mine', menu + [O(1)], 1, 1, greeted=True, tlt=100)
    yield from walk('the way out', menu + [O(2)], 1, 1, greeted=True, tlt=100)
    yield case('an unlisted button', menu + [O(3), H(1)], 3, greeted=True, tlt=100)
    yield case('greeted of the wrong type', talk, 1, greeted=5)
    yield case('greeted false', talk + [H(1)], 1, greeted=False)
