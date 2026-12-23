"""Cases for hassan-dialogue: what the original HassanDialogue does, recorded by oracle/hassan-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, inventory, room) plus the quest kit's
`questDefinitions` (PRINCE_ALI_RESCUE from its constructor values, a base-only quest) and `questStages`. Actions:
`register` (the dialogue), `openId` (Talk-to), `openArgs` (a null NPC), `handle` (Continue; an option is its button).
"""

CLASS = 'content.region.desert.alkharid.dialogue.HassanDialogue'
NPC = 923
INDEX = 24            # PrinceAliRescue's index
DEFINITION = ['PRINCE_ALI_RESCUE', 24, 23, 3, 273, 0, 1, 110]
JUG = 1937

NEEDED_EVENTS = ['add', 'groundCreatePlayer', 'setVarp', 'openComponent', 'jingle']

REGISTER = {'op': 'register', 'class': CLASS}
TALK = {'op': 'openId', 'key': NPC, 'npc': 0}


def H(b):
    return {'op': 'handle', 'b': b}


def O(n):
    """Option n of an options interface: its button n + 1 (the first line is the title)."""
    return H(n + 1)


def C(n):
    return [H(1)] * n


def case(name, actions, sweep=None, stage=0, registered=True, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', [NPC])
    out.setdefault('unstackable', [JUG])
    out['questDefinitions'] = [DEFINITION] if registered else []
    out['questStages'] = {str(INDEX): stage}
    return out, sweep


def cases():
    start = [REGISTER, TALK]
    yield case('greeting', start, 1)
    yield case('the topics', start + [H(1)], 2)
    yield case('help: the quest started', start + [H(1), O(1), H(1)], 4)
    yield case('help: the end', start + [H(1), O(1), H(1), H(1), H(1)], None)
    yield case('hot', start + [H(1), O(2), H(1)], 4)
    water = start + [H(1), O(2), H(1), H(1), H(1)]
    yield case('hot: the water', water, len(water) - 1)
    yield case('hot: the water dropped', water, len(water) - 1, room=0)
    yield case('hot: after', water + [H(1)], None)
    yield case('warriors', start + [H(1), O(3), H(1), H(1)], 4)
    yield case('warriors: after', start + [H(1), O(3), H(1), H(1), H(1)], None)
    for stage in [10, 20, 30, 40, 50, 100]:
        yield case(f'stage {stage}', start + C(2), 2 if stage in (10, 40, 100) else None, stage=stage)
    yield case('stage 5: nothing', start + C(3), 2, stage=5)
    yield case('stage 60: the reward', start + [H(1)], 2, stage=60, questRandom=[0])
    yield case('stage 60: after', start + C(3), None, stage=60, questRandom=[0])
    yield case('the quest unregistered', start, 1, registered=False)
    yield case('no npc', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': [None]}], None)
