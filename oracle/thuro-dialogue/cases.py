"""Cases for thuro-dialogue: what the original ThuroDialogue does, recorded by oracle/thuro-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, inventory, equipment, bankItems, freeSlots,
skills, mastered, attrs) plus the quest kit's `questClasses` (TheKnightsSword) and `questStages`. Actions:
`register`, `openId`, `openArgs` and `handle` (Continue; an option is its button). `sweep` is the index of an action
whose recorded calls each fail once in turn, or None.
"""

CLASS = 'content.region.asgarnia.dialogue.ThuroDialogue'
QUEST = 'content.region.asgarnia.falador.quest.TheKnightsSword'
NPC = 604
INDEX = 22
PORTRAIT, SWORD, PIE, ORE, BAR = 666, 667, 2325, 668, 2351

NEEDED_EVENTS = ['skillLevel', 'masteredSkills', 'removeAttribute']

SETUP = [{'op': 'register', 'class': CLASS}]
TALK = {'op': 'openId', 'key': NPC, 'npc': 0}


def H(b=1):
    return {'op': 'handle', 'b': b}


def O(n):
    return H(n + 1)


def C(n):
    return [H(1)] * n


def case(name, actions, sweep=None, stage=0, registered=True, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', [NPC])
    out.setdefault('skills', {'13': 1})
    out.setdefault('unstackable', [PORTRAIT, SWORD, PIE, ORE, BAR, 9795, 9796, 9797])
    out.setdefault('stackable', [995])
    out['questClasses'] = [QUEST] if registered else []
    out['questStages'] = {str(INDEX): stage}
    return out, sweep


def walk(name, prefix, steps, **kw):
    for n in range(len(steps) + 1):
        actions = prefix + steps[:n]
        yield case(f'{name} {n}', actions, len(actions) - 1, **kw)
    yield case(f'{name}: past the end', prefix + steps + [H()], None, **kw)


def cases():
    talk = SETUP + [TALK]
    cape = talk + [O(1)]
    rich = {str(995): 99000}
    for stage in (0, 20, 60):
        yield from walk(f'cape at stage {stage}, level 1', cape, C(2), stage=stage)
        yield from walk(f'cape at stage {stage}, bought', cape, C(3) + [O(1)] + C(2), stage=stage,
                        skills={'13': 99}, inventory=rich)
    yield from walk('cape: bought, mastered 2', cape, C(3) + [O(1)] + C(2), skills={'13': 99}, inventory=rich,
                    mastered=2)
    yield from walk('cape: declined', cape, C(3) + [O(2)] + C(1), skills={'13': 99})
    yield from walk('cape: full pack', cape, C(3) + [O(1)] + C(2), skills={'13': 99}, inventory=rich, freeSlots=1)
    yield from walk('cape: no coins', cape, C(3) + [O(1)] + C(1), skills={'13': 99})
    yield from walk('cape: short', cape, C(3) + [O(1)] + C(1), skills={'13': 99}, inventory={str(995): 98999})
    yield case('cape: button 9', cape + C(3) + [H(9)], None, skills={'13': 99})
    # "Something else.": the quest's stage.
    other = talk + [O(2)]
    for stage in (0, 10, 100):
        yield from walk(f'something else at stage {stage}', other, C(1), stage=stage)
    # The default branch's cape: reached from stage 0 with button 1 only via the attribute; a stage 0 Continue
    # at button 0 runs the quest switch.
    yield case('open: Continue', talk + [H(1)], None)
    yield case('open: button 9', talk + [H(9)], None)
    yield case('open: the attribute set before', talk, 1, attrs={'thurgo:1': True})
    # Stage 20: the pie.
    yield from walk('stage 20: no pie', other, C(2), stage=20)
    yield from walk('stage 20: the pie', other, [O(2)] + C(5), stage=20, inventory={str(PIE): 1})
    yield from walk('stage 20: dwarf, then the pie', other, [O(1)] + C(2) + [O(1)] + C(5), stage=20,
                    inventory={str(PIE): 1})
    yield from walk('stage 20: dwarf, then the sword', other, [O(1)] + C(2) + [O(2)] + C(2), stage=20,
                    inventory={str(PIE): 1})
    yield case('stage 20: button 9', other + [H(9)], None, stage=20, inventory={str(PIE): 1})
    yield case('stage 20: the pie gone', other + [O(2)] + C(4), None, stage=20, inventory={str(PIE): 1})
    # Stages 30 and 40.
    yield from walk('stage 30', other, C(7), stage=30)
    yield from walk('stage 40', other, C(5), stage=40)
    # Stage 50: the portrait.
    yield from walk('stage 50: no portrait', other, C(5), stage=50)
    yield from walk('stage 50: the portrait', other, C(9), stage=50, inventory={str(PORTRAIT): 1})
    # Stage 60: the sword.
    for where in ('inventory', 'equipment', 'bankItems'):
        yield from walk(f'stage 60: the sword in the {where}', other, C(4), stage=60, **{where: {str(SWORD): 1}})
    yield from walk('stage 60: nothing', other, C(4), stage=60)
    yield from walk('stage 60: the ore only', other, C(4), stage=60, inventory={str(ORE): 1, str(BAR): 1})
    yield from walk('stage 60: the materials', other, C(6), stage=60, inventory={str(ORE): 1, str(BAR): 2})
    yield case('unregistered', talk, 1, registered=False)
    yield case('unregistered, something else', other, None, registered=False)
    yield case('null npc', SETUP + [{'op': 'openArgs', 'key': NPC, 'args': [None]}], 1)
