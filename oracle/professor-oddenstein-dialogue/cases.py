"""Cases for professor-oddenstein-dialogue: what the original ProfessorOddensteinPlugin does (with ErnestDialogue,
which its machine's pulse opens), recorded by oracle/professor-oddenstein-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, inventory, npcAt) plus the quest kit's
`questClasses` (ErnestTheChicken) and `questStages`. Actions: `register` (a dialogue), `openId` (Talk-to),
`openArgs` (a null NPC), `handle` (Continue; an option is its button) and `pulse` (the machine's pulse run once).
`sweep` is the index of an action whose recorded calls each fail once in turn, or None.
"""

CLASS = 'content.region.misthalin.draynor.dialogue.ProfessorOddensteinPlugin'
ERNEST = 'content.region.misthalin.draynor.quest.ernest.ErnestDialogue'
QUEST = 'content.region.misthalin.draynor.quest.ernest.ErnestTheChicken'
NPC, CHICKEN = 286, 288
INDEX = 19
OIL, GAUGE, TUBE = 277, 271, 276

NEEDED_EVENTS = ['lockForever', 'findNpc', 'submitPulse', 'faceLocation', 'projectileCreate', 'npcCreate',
                 'npcSetAttribute', 'npcInit', 'npcClear', 'setVarbit']

REGISTER = [{'op': 'register', 'class': CLASS}, {'op': 'register', 'class': ERNEST}]
TALK = {'op': 'openId', 'key': NPC, 'npc': 0}
PULSE = {'op': 'pulse', 'i': 0}
ALL = {str(OIL): 1, str(GAUGE): 1, str(TUBE): 1}


def H(b=1):
    return {'op': 'handle', 'b': b}


def O(n):
    return H(n + 1)


def C(n):
    return [H(1)] * n


def case(name, actions, sweep=None, stage=0, registered=True, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', [NPC, CHICKEN])
    out.setdefault('unstackable', [OIL, GAUGE, TUBE])
    out.setdefault('stackable', [995])
    out.setdefault('questRandom', [0])
    out['questClasses'] = [QUEST] if registered else []
    out['questStages'] = {str(INDEX): stage}
    return out, sweep


def walk(name, prefix, steps, **kw):
    for n in range(len(steps) + 1):
        actions = prefix + steps[:n]
        yield case(f'{name} {n}', actions, len(actions) - 1, **kw)
    yield case(f'{name}: past the end', prefix + steps + [H()], None, **kw)


def cases():
    start = REGISTER + [TALK]
    for stage in (0, 100):
        menu = start + (C(1) if stage == 0 else [])
        yield from walk(f'stage {stage}: open', start, C(1) if stage == 0 else [], stage=stage)
        yield from walk(f'stage {stage}: the machine', menu, [O(1)] + C(3), stage=stage)
        yield from walk(f'stage {stage}: the house', menu, [O(2)] + C(2), stage=stage)
        yield case(f'stage {stage}: an unknown button', menu + [H(9)], len(menu), stage=stage)
    menu = start + C(1)
    yield from walk('stage 10: Ernest', menu, [O(1)] + C(17), stage=10)
    yield from walk('stage 10: the machine', menu, [O(2)] + C(8), stage=10)
    yield from walk('stage 10: the house', menu, [O(3)] + C(2), stage=10)
    yield case('stage 10: an unknown button', menu + [H(9)], len(menu), stage=10)
    yield from walk('stage 20: looking', start, C(3), stage=20)
    for missing in (OIL, GAUGE, TUBE):
        held = {k: v for k, v in ALL.items() if k != str(missing)}
        yield case(f'stage 20: without {missing}', start + C(1), len(start), stage=20, inventory=held)
    give = start + C(3)
    yield from walk('stage 20: everything', start, C(3), stage=20, inventory=ALL)
    yield case('stage 20: given, the chicken gone', give, len(give) - 1, stage=20, inventory=ALL, npcs=[NPC])
    for n in range(1, 7):
        actions = give + [PULSE] * n
        yield case(f'stage 20: the pulse {n}', actions, len(actions) - 1, stage=20, inventory=ALL,
                   npcAt=[3108, 3362, 2])
    machine = give + [PULSE] * 5
    yield from walk('stage 20: Ernest', machine, C(3), stage=20, inventory=ALL, npcAt=[3108, 3362, 2])
    yield case('stage 20: the pulse past its end', machine + [PULSE, PULSE], None, stage=20, inventory=ALL)
    yield case('stage 20: the pulse, a part gone', give + [PULSE] * 5, len(give) + 4, stage=20,
               inventory={str(OIL): 1, str(GAUGE): 1, str(TUBE): 1}, room=None)
    yield case('stage 20: the pulse, the chicken gone', give + [PULSE] * 5, len(give) + 4, stage=20, inventory=ALL,
               npcs=[NPC])
    for stage in (5, 30, -1):
        yield from walk(f'stage {stage}: nothing', start, C(1), stage=stage)
    yield case('unregistered', start, len(start) - 1, registered=False)
    yield case('unregistered: Continue', start + [H()], len(start), registered=False)
    null = REGISTER + [{'op': 'openArgs', 'key': NPC, 'args': [None]}]
    yield case('null npc', null, len(null) - 1)
    yield case('null npc, stage 20: given', null + C(3), len(null) + 2, stage=20, inventory=ALL)
