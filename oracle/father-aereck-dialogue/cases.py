"""Cases for father-aereck-dialogue: what the original FatherAereckDialogue does, recorded by
oracle/father-aereck-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, attrs) plus the quest kit's `questClasses`
(RestlessGhost, registered through ClassScanner's QUEST branch) and `questStages`. Actions: `register` (the
dialogue), `openId` (Talk-to), `openArgs` (a null NPC), `handle` (Continue; an option is its button).
`sweep` is the index of an action whose recorded calls each fail once in turn, or None.
"""

CLASS = 'content.region.misthalin.lumbridge.quest.therestlessghost.FatherAereckDialogue'
QUEST = 'content.region.misthalin.lumbridge.quest.therestlessghost.RestlessGhost'
NPC = 456
INDEX = 25            # RestlessGhost's index

NEEDED_EVENTS = ['gameContainsKey', 'openComponent', 'finishTask', 'definePlugin']

REGISTER = {'op': 'register', 'class': CLASS}
TALK = {'op': 'openId', 'key': NPC, 'npc': 0}


def H(b=1):
    return {'op': 'handle', 'b': b}


def O(n):
    """Option n of an options interface: its button n + 1 (the interpreter passes buttonId - 1)."""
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


def walk(name, prefix, steps, stage=0, **world):
    """Each prefix of a path, the last action swept; then one Continue past its end."""
    for n in range(len(steps) + 1):
        actions = prefix + steps[:n]
        yield case(f'{name} {n}', actions, len(actions) - 1, stage=stage, **world)
    yield case(f'{name}: past the end', prefix + steps + [H()], None, stage=stage, **world)


def cases():
    start = [REGISTER, TALK]
    menu = start + C(1)
    for stage, title in [(0, 'before'), (100, 'after')]:
        yield case(f'{title}: welcome', start, 1, stage=stage)
        yield case(f'{title}: the menu', menu, 2, stage=stage)
        # The gravestone: the interface and the diary task after the line.
        yield from walk(f'{title}: gravestone', menu, [O(1), H()], stage=stage)
        # Saradomin: both menus, each branch.
        sara = menu + [O(2)] + C(3)
        yield from walk(f'{title}: Saradomin', menu, [O(2)] + C(3), stage=stage)
        yield from walk(f'{title}: THAT Saradomin', sara, [O(1), H(), H()], stage=stage)
        alien = sara + [O(2), H(), H()]
        yield from walk(f'{title}: not from this world', sara, [O(2), H(), H()], stage=stage)
        yield from walk(f'{title}: not me', alien, [O(1), H(), H()], stage=stage)
        yield from walk(f'{title}: my disguise', alien, [O(2), H(), H()], stage=stage)
        yield from walk(f'{title}: nice place', menu, [O(3), H()], stage=stage)
        yield case(f'{title}: an unknown button', menu + [H(9)], 3, stage=stage)
        yield case(f'{title}: an unknown button, then Continue', menu + [H(9), H()], None, stage=stage)
    # The quest: declined, accepted.
    yield from walk('quest', menu, [O(4), H()])
    asked = menu + [O(4), H(), H()]
    yield from walk('declined', asked, [O(2), H(), H()])
    yield from walk('accepted', asked, [O(1)] + C(9))
    yield case('accepted: an unknown button', asked + [H(9)], 5)
    yield case('the 5th option after the quest', menu + [O(4)], 3, stage=100)
    # Each stage's opening.
    yield from walk('stage 10', start, C(4), stage=10)
    yield from walk('stage 10, urhney seen', start, C(2), stage=10, attrs={'restless-ghost:urhney': True})
    yield from walk('stage 20', start, C(2), stage=20)
    yield from walk('stage 30', start, C(6), stage=30)
    yield from walk('stage 40', start, C(2), stage=40)
    for stage in (1, 15, 50, 99, -1):
        yield case(f'stage {stage}: welcome', start + [H()], 2, stage=stage)
    yield case('unregistered', start, 1, registered=False)
    yield case('null npc', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': [None]}], 1)
    yield case('null npc: Continue', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': [None]}, H()], 2)
