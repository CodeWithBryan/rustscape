"""Cases for dr-harlow-dialogue: what the original DrHarlowDialogue does, recorded by
oracle/dr-harlow-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, npcAt, inventory, bankItems, freeSlots) plus
the quest kit's `questClasses` (VampireSlayer, registered through ClassScanner's QUEST branch) and `questStages`.
Actions: `register` (the dialogue), `openId` (Talk-to), `openArgs` (a null NPC), `handle` (Continue; an option is
its button). `sweep` is the index of an action whose recorded calls each fail once in turn, or None.
"""

CLASS = 'content.region.misthalin.varrock.dialogue.DrHarlowDialogue'
QUEST = 'content.region.misthalin.draynor.quest.vampire.VampireSlayer'
NPC = 756
INDEX = 30            # VampireSlayer's index
STAKE, BEER = 1549, 1917
INN = [3223, 3398, 0]

NEEDED_EVENTS = ['groundCreate', 'npcLocation']

REGISTER = {'op': 'register', 'class': CLASS}
TALK = {'op': 'openId', 'key': NPC, 'npc': 0}


def H(b=1):
    return {'op': 'handle', 'b': b}


def O(n):
    """Option n of an options interface: its button n + 1 (the interpreter passes buttonId - 1)."""
    return H(n + 1)


def C(n):
    """n Continues."""
    return [H(1)] * n


def case(name, actions, sweep=None, stage=0, registered=True, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', [NPC])
    out.setdefault('npcAt', INN)
    out.setdefault('unstackable', [STAKE, BEER])
    out['questClasses'] = [QUEST] if registered else []
    out['questStages'] = {str(INDEX): stage}
    return out, sweep


def cases():
    start = [REGISTER, TALK]
    yield case('not started: the plea', start, 1)
    yield case('not started: enough', start + C(1), 2)
    yield case('not started: the end', start + C(2), 2)
    yield case('not started: after the end', start + C(3), None)
    # Stage 10: the options; Morgan asks for help (to 20).
    yield case('stage 10: the options', start + C(1), 2, stage=10)
    yield case('stage 10: enough', start + C(1) + [O(1)], 3, stage=10)
    yield case('stage 10: enough, the end', start + C(1) + [O(1), H()], 4, stage=10)
    morgan = start + C(1) + [O(2)]
    yield case('stage 10: Morgan', morgan, 3, stage=10)
    for n in range(1, 6):
        yield case(f'stage 10: Morgan +{n}', morgan + C(n), len(morgan) + n - 1, stage=10)
    yield case('stage 10: Morgan, the stage set', morgan + C(6), len(morgan) + 5, stage=10)
    yield case('stage 10: Morgan, after', morgan + C(7), None, stage=10)
    yield case('stage 10: an unknown button', start + C(1) + [H(9)], 3, stage=10)
    # Stages 20 and 30: the beer.
    for stage, world in [(20, {}), (30, {'inventory': {str(STAKE): 1}}), (30, {'bankItems': {str(STAKE): 1}})]:
        label = f'stage {stage}' + (' (a stake ' + ('held' if 'inventory' in world else 'banked') + ')' if world else '')
        yield case(f'{label}: no beer', start + C(1), 2, stage=stage, **world)
        yield case(f'{label}: no beer, the end', start + C(2), 2, stage=stage, **world)
        inv = dict(world.get('inventory', {}))
        inv[str(BEER)] = 1
        w = dict(world, inventory=inv)
        yield case(f'{label}: the beer', start + C(1), 2, stage=stage, **w)
        yield case(f'{label}: given', start + C(2), 3, stage=stage, **w)
        for n in range(1, 6):
            yield case(f'{label}: given +{n}', start + C(2 + n), 2 + n, stage=stage, **w)
        yield case(f'{label}: the stake', start + C(8), 8, stage=stage, **w)
        yield case(f'{label}: the stake, full', start + C(8), 8, stage=stage, freeSlots=0, **w)
        for n in range(1, 4):
            yield case(f'{label}: the advice +{n}', start + C(8 + n), 8 + n, stage=stage, **w)
        yield case(f'{label}: the end', start + C(12), 12, stage=stage, **w)
        yield case(f'{label}: after the end', start + C(13), None, stage=stage, **w)
    yield case('stage 20: the removal fails', start + C(2), 3, stage=20, inventory={str(BEER): 1}, room=[])
    # Stage 30 with no stake anywhere: it is handed again, before any beer.
    yield case('stage 30: the stake again', start + C(1), 2, stage=30)
    yield case('stage 30: the stake again, full', start + C(1), 2, stage=30, freeSlots=0)
    yield case('stage 30: the stake again, a beer held', start + C(1), 2, stage=30, inventory={str(BEER): 1})
    yield case('stage 30: the stake again, the advice', start + C(2), 3, stage=30)
    yield case('stage 30: the stake again, after', start + C(5), None, stage=30)
    yield case('stage 30: a stake held and banked', start + C(1), 2, stage=30, inventory={str(STAKE): 1},
               bankItems={str(STAKE): 1})
    # Other stages: enough.
    for stage in (1, 15, 29, 99, 100, -1):
        yield case(f'stage {stage}: enough', start + C(1), 2, stage=stage)
    yield case('unregistered', start + C(1), 2, registered=False)
    yield case('null npc', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': [None]}], 1)
    yield case('null npc: Continue', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': [None]}, H()], None)
    yield case('null npc: the stake dropped', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': [None]}, H()], 2,
               stage=30, freeSlots=0)
