"""Cases for asyff-dialogue: what the original does, recorded by oracle/asyff-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, attrs, items, male, ...: see
oracle/dialogue-dsl/Harness.java `world`) plus the kit's (`settings`: null for no settings, `serverName`, `shop`:
what NPC.openShop answers, true when absent) and its `actions`. Actions: `register` (class: the scanned name),
`openId` (key, npc: an index into npcs), `handle` (c: interface, b: button, the Continue packet; option N of an
options interface is button N + 1), `close` and the other dialogue-dsl actions. `sweep` is the index of an action
whose recorded calls each fail once in turn, or None.

The port's overlay InterfaceManager records open(Component) as "openComponent" (stage 20); FurClothingInterface,
the component's plugin, is not compiled here (fixtures/skill-items has it).
"""

CLASS = 'content.region.misthalin.varrock.dialogue.AsyffDialogue'
NPC = 554

# Recorded call names the corpus must reach (the generator fails without them).
NEEDED_EVENTS = ['openShop', 'openComponent', 'closeChatbox']

REGISTER = {'op': 'register', 'class': CLASS}
TALK = {'op': 'openId', 'key': NPC, 'npc': 0}
CLOSE = {'op': 'close'}


def H(b=1, c=None):
    """The Continue packet: interp.handle(c, b). Option N of an options interface is button N + 1."""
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
    # Stages 0 to 3: the player's question, two laughs, the four options.
    for n in range(1, 4):
        yield case('talk %d' % n, start + [H()] * n, 1 + n)
    menu = start + [H()] * 4
    yield case('options', menu, 5)
    # Option 1: the player's line, then end() and NPC.openShop(player); a Continue after.
    yield case('shop', menu + [H(2)], 6)
    yield case('shop open', menu + [H(2), H()], 7)
    yield case('shop after', menu + [H(2), H(), H()], None)
    yield case('shop refused', menu + [H(2), H()], None, shop=False)
    # Option 2: the hunting line, then end() and interfaceManager.open(Component(477)).
    yield case('hunting', menu + [H(3)], 6)
    yield case('hunting open', menu + [H(3), H()], 7)
    yield case('hunting after', menu + [H(3), H(), H()], None)
    # Option 3: the end.
    yield case('leave', menu + [H(4)], 6)
    yield case('leave end', menu + [H(4), H()], 7)
    # Option 4: the feathers, two pages, the player's line, then the shop (stage 10).
    feathers = menu + [H(5)]
    yield case('materials', feathers, 6)
    for n in range(1, 4):
        yield case('materials %d' % n, feathers + [H()] * n, 6 + n)
    yield case('materials shop', feathers + [H()] * 4, 10)
    # Buttons that are no option (buttonId 0 and 5) keep stage 4 and send nothing; a valid one after them works.
    yield case('button out of range', menu + [H(6), H(1), H(3)], 7)
    yield case('greeting any button', start + [H(5, 64), H(3, 230)], 3)
    yield case('talk again', menu + [H(3), H(), TALK, H()], 9)
    # Lifecycle around the plugin.
    yield case('not registered', [TALK], 0)
    yield case('registered only', [REGISTER], 0)
    yield case('unregistered id', [REGISTER, {'op': 'openId', 'key': 555, 'npc': 0}], 1, npcs=[555])
    yield case('opened without npc', [REGISTER, {'op': 'openId', 'key': NPC}], 1)
    yield case('closed then continue', [REGISTER, TALK, CLOSE, H()], None)
    yield case('female', menu + [H(3), H()], None, male=False)
