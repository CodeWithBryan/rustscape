"""Cases for kazgar-dialogue: what the original KazgarDialogue does, recorded by oracle/kazgar-dialogue/generate.py.

`cases()` yields (case, sweep). Actions: `register`, `openId` (Talk-to), `openArgs`, `handle` (Continue; an option is
its button).
"""

CLASS = 'content.region.misthalin.dorgeshuun.quest.thelosttribe.KazgarDialogue'
NPC = 2085

NEEDED_EVENTS = ['GoblinFollower.sendToMines']

REGISTER = {'op': 'register', 'class': CLASS}
TALK = {'op': 'openId', 'key': NPC, 'npc': 0}


def H(b):
    return {'op': 'handle', 'b': b}


def O(n):
    return H(n + 1)


def case(name, actions, sweep=None, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', [NPC])
    return out, sweep


def cases():
    start = [REGISTER, TALK]
    yield case('the options', start, 1)
    for n in range(4):
        yield case(f'who are you: {n} continues', start + [O(1)] + [H(1)] * n, 2 + n)
    for n in range(4):
        yield case(f'the way to the mine: {n} continues', start + [O(2)] + [H(1)] * n, 2 + n)
    yield case('an unlisted button', start + [O(3), H(1)], 2)
    yield case('a null npc', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': [None]}], 1)
