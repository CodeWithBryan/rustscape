"""Cases for capeless-master-crafter-dialogue: what the original does, recorded by
oracle/capeless-master-crafter-dialogue/generate.py.

`cases()` yields (case, sweep). The plugin does not override open: DialoguePlugin.open runs handle(0, 0), which
says the one npcl line and sets stage END_DIALOGUE; every later handle says it again (handle reads no stage).
"""

CLASS = 'content.region.asgarnia.dialogue.CapelessMasterCrafterDialogue'
NPC = 2732

# Recorded call names the corpus must reach (the generator fails without them).
NEEDED_EVENTS = []

REGISTER = {'op': 'register', 'class': CLASS}
TALK = {'op': 'openId', 'key': NPC, 'npc': 0}
CLOSE = {'op': 'close'}


def H(b, c=None):
    action = {'op': 'handle', 'b': b}
    if c is not None:
        action['c'] = c
    return action


def case(name, actions, sweep=None, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', [NPC])
    return out, sweep


def cases():
    start = [REGISTER, TALK]
    yield case('greeting', start, 1)
    yield case('continue', start + [H(1)], 2)
    yield case('continue twice', start + [H(1), H(1)], 3)
    yield case('other button', start + [H(3, 228)], 2)
    yield case('closed', start + [CLOSE, H(1)], 2)
    yield case('not registered', [TALK], 0)
    yield case('opened without npc', [REGISTER, {'op': 'openId', 'key': NPC}, H(1)], 1)
    yield case('no settings', start, None, settings=None)
