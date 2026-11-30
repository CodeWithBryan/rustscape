"""Cases for lumbridge-shop-keeper-dialogue: what the original does, recorded by
oracle/lumbridge-shop-keeper-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, attrs, items, male, ...: see
oracle/dialogue-dsl/Harness.java `world`) plus the kit's (`settings`: null for no settings, `serverName`, `shop`:
what NPC.openShop answers, true when absent) and its `actions`. Actions: `register` (class: the scanned name),
`openId` (key, npc: an index into npcs), `handle` (c: interface, b: button, the Continue packet), `close`, `input`
(v), `closeEvent` and the other dialogue-dsl actions. `sweep` is the index of an action whose recorded calls each
fail once in turn, or None.

NPC.openShop's own body (the assistant's keeper, Shops, the interfaces) is not compiled: the stand-in records the
call and answers from the world; the native side's content::Services::open_shop is the live world's.
"""

CLASS = 'content.region.misthalin.lumbridge.dialogue.LumbridgeShopKeeperDialogue'
KEEPER = 520
ASSISTANT = 521

# Recorded call names the corpus must reach (the generator fails without them): the shop and the end's close.
NEEDED_EVENTS = ['openShop', 'closeChatbox']

REGISTER = {'op': 'register', 'class': CLASS}
CLOSE = {'op': 'close'}


def talk(key=KEEPER):
    return {'op': 'openId', 'key': key, 'npc': 0}


def H(b=1, c=None):
    """The Continue packet: interp.handle(c, b). Option N of an options interface is button N + 1."""
    action = {'op': 'handle', 'b': b}
    if c is not None:
        action['c'] = c
    return action


def case(name, actions, sweep=None, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', [KEEPER])
    return out, sweep


def cases():
    for key in (KEEPER, ASSISTANT):
        who = 'keeper' if key == KEEPER else 'assistant'
        w = dict(npcs=[key])
        start = [REGISTER, talk(key)]
        menu = start + [H()]
        yield case(f'{who} greeting', start, 1, **w)
        yield case(f'{who} options', menu, 2, **w)
        # Option 1 (buttonId 1): end(), then NPC.openShop(player); a Continue after.
        yield case(f'{who} shop', menu + [H(2)], 3, **w)
        yield case(f'{who} shop after', menu + [H(2), H()], None, **w)
        # Option 2: the three-line answer, then the end and a Continue past it.
        yield case(f'{who} how', menu + [H(3)], 3, **w)
        yield case(f'{who} how end', menu + [H(3), H()], 4, **w)
        yield case(f'{who} how after the end', menu + [H(3), H(), H()], None, **w)
        # Option 3: the end.
        yield case(f'{who} no thanks', menu + [H(4)], 3, **w)
        yield case(f'{who} no thanks after', menu + [H(4), H()], None, **w)
    # openShop answering false changes nothing the dialogue does.
    yield case('shop refused', [REGISTER, talk(), H(), H(2)], None, shop=False)
    # Buttons that are no option (buttonId 4 and 0) keep stage 1 and send nothing; a valid one after them still
    # works. The button on the greeting (stage 0) is not read: the options come whatever is pressed.
    yield case('button out of range', [REGISTER, talk(), H(), H(5), H(1), H(4)], 3)
    yield case('greeting any button', [REGISTER, talk(), H(5, 64), H(3)], 3)
    # Talking again after the shop.
    yield case('talk again', [REGISTER, talk(), H(), H(2), talk(), H()], 5)
    # Lifecycle around the plugin.
    yield case('not registered', [talk()], 0)
    yield case('unregistered id', [REGISTER, talk(522)], 1, npcs=[522])
    yield case('opened without npc', [REGISTER, {'op': 'openId', 'key': KEEPER}, H()], 1)
    yield case('opened without npc shop', [REGISTER, {'op': 'openId', 'key': KEEPER}, H(), H(2)], None)
    yield case('closed then continue', [REGISTER, talk(), CLOSE, H()], None)
    yield case('registered only', [REGISTER], 0)
