"""Cases for leela-dialogue: what the original LeelaDialogue does, recorded by oracle/leela-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, inventory, bankItems, room) plus the quest
kit's `questDefinitions` (PRINCE_ALI_RESCUE from its constructor values, a base-only quest) and `questStages`.
"""

CLASS = 'content.region.misthalin.draynor.dialogue.LeelaDialogue'
NPC = 915
INDEX = 24
DEFINITION = ['PRINCE_ALI_RESCUE', 24, 23, 3, 273, 0, 1, 110]
KEY, COINS, ROPE, SKIRT, WIG, PASTE = 2418, 995, 954, 1013, 2419, 2424

NEEDED_EVENTS = ['add', 'remove', 'containsItem', 'contains', 'groundCreatePlayer', 'newItem']

REGISTER = {'op': 'register', 'class': CLASS}
TALK = {'op': 'openId', 'key': NPC, 'npc': 0}


def H(b):
    return {'op': 'handle', 'b': b}


def O(n):
    return H(n + 1)


def C(n):
    return [H(1)] * n


def case(name, actions, sweep=None, stage=0, registered=True, **world):
    out = dict(name=name, actions=actions)
    for k in ('inventory', 'bankItems'):
        if k in world:
            world[k] = {str(i): n for i, n in world[k].items()}
    out.update(world)
    out.setdefault('npcs', [NPC])
    out.setdefault('unstackable', [KEY, ROPE, SKIRT, WIG, PASTE])
    out.setdefault('stackable', [COINS])
    out['questDefinitions'] = [DEFINITION] if registered else []
    out['questStages'] = {str(INDEX): stage}
    return out, sweep


def cases():
    start = [REGISTER, TALK]
    for stage in [0, 5, 60, 100]:
        yield case(f'stage {stage}', start + C(3), 1 if stage in (0, 60) else None, stage=stage)
    # Stage 20: the plan.
    yield case('stage 20: topics', start + C(2), 2, stage=20)
    disguise = start + C(2) + [O(1)] + C(7)
    yield case('stage 20: disguise, nothing held', disguise, 5, stage=20)
    yield case('stage 20: disguise, all held', disguise, 5, stage=20, inventory={WIG: 1, SKIRT: 1, PASTE: 1, ROPE: 1})
    yield case('stage 20: disguise, two held', disguise, 6, stage=20, inventory={WIG: 1, PASTE: 1})
    yield case('stage 20: disguise, the rope', start + C(2) + [O(1)] + C(6), 8, stage=20, inventory={ROPE: 1, SKIRT: 1})
    for n in (2, 3, 4):
        yield case(f'stage 20: topic {n}', start + C(2) + [O(n)] + C(4), 4 if n == 2 else None, stage=20)
    # Stage 30: the key.
    key = start + C(3)
    yield case('stage 30: the key', key, len(key) - 1, stage=30)
    yield case('stage 30: the key dropped', key, len(key) - 1, stage=30, room=0)
    yield case('stage 30: after', key + C(2), None, stage=30)
    # Stages 40 and 50.
    for stage in (40, 50):
        yield case(f'stage {stage}: held, the plans', start + [H(1)], 2, stage=stage, inventory={KEY: 1})
        for n in (1, 2, 3, 4):
            yield case(f'stage {stage}: plan {n}', start + [H(1), O(n)] + C(3), 3 if n == 1 else None, stage=stage,
                       inventory={KEY: 1})
    yield case('stage 40: banked', start + [H(1)], 1, stage=40, bankItems={KEY: 1})
    yield case('stage 40: lost, no coins', start + C(3), 2, stage=40)
    yield case('stage 40: lost, bought', start + C(4), 3, stage=40, inventory={COINS: 20})
    yield case('stage 50: lost, exactly 15', start + C(5), 3, stage=50, inventory={COINS: 15})
    yield case('stage 40: lost, bought, dropped', start + C(4), 3, stage=40, inventory={COINS: 20}, room=0)
    yield case('the quest unregistered', start, 1, registered=False)
    yield case('no npc', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': [None]}], None)
