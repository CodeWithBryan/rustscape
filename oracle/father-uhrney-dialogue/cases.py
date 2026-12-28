"""Cases for father-uhrney-dialogue: what the original FatherUhrneyDialogue does, recorded by
oracle/father-uhrney-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, attrs) plus the quest kit's `questClasses`
(RestlessGhost, registered through ClassScanner's QUEST branch) and `questStages`. Actions: `register` (the
dialogue), `openId` (Talk-to), `openArgs` (a null NPC), `handle` (Continue; an option is its button).
`sweep` is the index of an action whose recorded calls each fail once in turn, or None.
"""

CLASS = 'content.region.misthalin.lumbridge.quest.therestlessghost.FatherUhrneyDialogue'
QUEST = 'content.region.misthalin.lumbridge.quest.therestlessghost.RestlessGhost'
NPC = 458
INDEX = 25            # RestlessGhost's index

NEEDED_EVENTS = ['gameContainsKey', 'gameSetAttribute', 'finishTask', 'definePlugin']
AMULET = 552
SEEN = {'restless-ghost:urhney': True}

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
    yield case('meditating', start, 1)
    # Stage 0: friendly or repossess.
    yield case('stage 0: the menu', menu, 2)
    yield from walk('stage 0: friendly', menu, [O(1), H(), H()])
    yield from walk('stage 0: repossess', menu, [O(2), H(), H()])
    rep = menu + [O(2), H(), H()]
    yield from walk('mortgage', rep, [O(1)] + C(5))
    yield from walk('just wanted it', rep, [O(2), H()])
    yield case('repossess: an unknown button', rep + [H(9)], 5)
    yield case('stage 0: an unknown button', menu + [H(9)], 3)
    # Stage 10: Aereck's errand.
    yield from walk('stage 10: friendly', menu, [O(1), H(), H()], stage=10)
    yield from walk('stage 10: repossess', menu, [O(3), H()], stage=10)
    yield from walk('stage 10: sent', menu, [O(2)] + C(11), stage=10, unstackable=[AMULET])
    yield case('stage 10: sent, full', menu + [O(2)] + C(8), 10, stage=10, freeSlots=0)
    yield case('stage 10: sent, full, Continue', menu + [O(2)] + C(9), None, stage=10, freeSlots=0)
    yield case('stage 10: an unknown button', menu + [H(9)], 3, stage=10)
    # The lost amulet: seen (or the quest complete).
    for name, stage, attrs in [('seen', 20, SEEN), ('complete', 100, None), ('seen at 40', 40, SEEN)]:
        w = dict(stage=stage, unstackable=[AMULET])
        if attrs:
            w['attrs'] = attrs
        yield case(f'{name}: the menu', menu, 2, **w)
        yield from walk(f'{name}: friendly', menu, [O(1), H(), H()], **w)
        yield from walk(f'{name}: repossess', menu, [O(3), H()], **w)
        lost = menu + [O(2)]
        yield from walk(f'{name}: lost, none', lost, C(6), **w)
        yield from walk(f'{name}: lost, held', lost, C(3), inventory={str(AMULET): 1}, **w)
        yield from walk(f'{name}: lost, worn', lost, C(3), equipment={str(AMULET): 1}, **w)
        yield from walk(f'{name}: lost, banked', lost, C(3), bankItems={str(AMULET): 1}, **w)
        yield case(f'{name}: an unknown button', menu + [H(9)], 3, **w)
    # Any other state: no menu.
    for stage in (20, 30, 40, 1, -1):
        yield case(f'stage {stage}, unseen: Continue', menu, 2, stage=stage)
        yield case(f'stage {stage}, unseen: Continue twice', menu + [H()], None, stage=stage)
    yield case('unregistered', menu, 2, registered=False)
    yield case('null npc', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': [None]}], 1)
    yield case('null npc: Continue', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': [None]}, H()], 2)
