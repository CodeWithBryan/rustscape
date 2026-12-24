"""Cases for joe-guard-dialogue: what the original JoeGuardDialogue does, recorded by
oracle/joe-guard-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, inventory, attrs) plus the quest kit's
`questDefinitions` (PRINCE_ALI_RESCUE from its constructor values, a base-only quest) and `questStages`.
"""

CLASS = 'content.region.misthalin.draynor.dialogue.JoeGuardDialogue'
NPC = 916
INDEX = 24
DEFINITION = ['PRINCE_ALI_RESCUE', 24, 23, 3, 273, 0, 1, 110]
BEER = 1917

NEEDED_EVENTS = ['remove', 'contains', 'containsItem', 'setAttribute', 'getAttribute']

REGISTER = {'op': 'register', 'class': CLASS}
TALK = {'op': 'openId', 'key': NPC, 'npc': 0}


def H(b):
    return {'op': 'handle', 'b': b}


def C(n):
    return [H(1)] * n


def case(name, actions, sweep=None, stage=0, registered=True, **world):
    out = dict(name=name, actions=actions)
    for k in ('inventory', 'bankItems'):
        if k in world:
            world[k] = {str(i): n for i, n in world[k].items()}
    out.update(world)
    out.setdefault('npcs', [NPC])
    out.setdefault('unstackable', [BEER])
    out['questDefinitions'] = [DEFINITION] if registered else []
    out['questStages'] = {str(INDEX): stage}
    return out, sweep


def cases():
    start = [REGISTER, TALK]
    for stage in [0, 20, 40, 50, 60, 100]:
        yield case(f'stage {stage}: talk', start + C(4), 1 if stage in (0, 40, 60) else None, stage=stage)
    yield case('stage 40: two beers', start + C(3), 1, stage=40, inventory={BEER: 2})
    drink = start + C(10)
    yield case('stage 40: three beers', drink, 9, stage=40, inventory={BEER: 3})
    yield case('stage 40: drunk', drink + C(3), None, stage=40, inventory={BEER: 3})
    yield case('stage 40: the first beer', start + C(4), 4, stage=40, inventory={BEER: 3})
    yield case('stage 40: already drunk', start + C(4), 1, stage=40, attrs={'guard-drunk': True}, inventory={BEER: 3})
    yield case('the quest unregistered', start, 1, registered=False)
    yield case('no npc', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': [None]}], None)
