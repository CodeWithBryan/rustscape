"""Cases for woodsman-tutor-dialogue: what the original does, recorded by oracle/woodsman-tutor-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, attrs, items, male, ...: see
oracle/dialogue-dsl/Harness.java `world`) plus the kit's (`settings`: null for no settings, `serverName`) and the
kit stand-ins' (oracle/content-kit/stand-ins): `skills` (skill index to level, default 1), `mastered` (default 0),
`freeSlots` (default 28) and `inventory` (item id to amount, read by contains). Actions: `register` (class: the
scanned name), `openId` (key, npc: an index into npcs), `handle` (c: interface, b: button, the Continue packet),
`close` and the other dialogue-dsl actions. `sweep` is the index of an action whose recorded calls each fail once
in turn, or None. The plugin's handle receives the packet's button minus one: option N of an options interface is
button N + 1.
"""

CLASS = 'content.region.misthalin.lumbridge.dialogue.WoodsmanTutorDialogue'
NPC = 4906
WOODCUTTING = '8'

# Recorded call names the corpus must reach (the generator fails without them): every service of the port.
NEEDED_EVENTS = ['skillLevel', 'masteredSkills', 'freeSlots', 'contains', 'remove', 'add', 'newItem',
                 'itemDef', 'closeChatbox']

REGISTER = {'op': 'register', 'class': CLASS}
TALK = {'op': 'openId', 'key': NPC, 'npc': 0}
CLOSE = {'op': 'close'}
MASTER = {'skills': {WOODCUTTING: 99}}
COINS = {'995': 99000}


def H(b, c=None):
    """The Continue packet: interp.handle(c, b)."""
    action = {'op': 'handle', 'b': b}
    if c is not None:
        action['c'] = c
    return action


def case(name, actions, sweep=None, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', [NPC])
    # The items' stackability, as the item definitions give it (coins stack; the woodcutting cape, trimmed cape and hood do not): the kit's Container
    # stand-in reads it from the case for a size check (oracle/content-kit/stand-ins/core/game/container/Container.java).
    out.setdefault('stackable', [995])
    out.setdefault('unstackable', [9807, 9808, 9809])
    return out, sweep


def cases():
    start = [REGISTER, TALK]
    trees = start + [H(2), H(1)]
    # Below 99 Woodcutting: the menu (stage 500).
    yield case('menu', start, 1)
    yield case('menu level 98', start, None, skills={WOODCUTTING: 98})
    # Trees and axes: the player's line (a null expression), the Trees menu (stage 511), each topic and back to it.
    yield case('trees question', start + [H(2)], 2)
    yield case('trees menu', trees, 3)
    yield case('oak and willow', trees + [H(2), H(1), H(1), H(1), H(6)], 4)
    yield case('oak lands', trees + [H(2), H(1)], 5)
    yield case('willow', trees + [H(2), H(1), H(1)], 6)
    yield case('oak back to trees', trees + [H(2), H(1), H(1), H(1)], 7)
    yield case('maple and yew', trees + [H(3), H(1), H(1)], 4)
    yield case('yew', trees + [H(3), H(1)], 5)
    yield case('magic and others', trees + [H(4), H(1), H(1)], 4)
    yield case('hollow trees', trees + [H(4), H(1)], 5)
    yield case('axes', trees + [H(5), H(1), H(1), H(1), H(1)], 4)
    yield case('axes combat', trees + [H(5), H(1)], 5)
    yield case('axes better', trees + [H(5), H(1), H(1)], 6)
    yield case('axes rune', trees + [H(5), H(1), H(1), H(1)], 7)
    yield case('back to teaching', trees + [H(6), H(4), H(1), H(1)], 4)
    yield case('trees button out of range', trees + [H(9), H(2)], 4)
    # The cape question (stage 520 then 530: the end) and goodbye.
    yield case('cape', start + [H(3), H(1), H(1), H(1)], 3)
    yield case('cape question', start + [H(3)], 2)
    yield case('goodbye', start + [H(4), H(1), H(1)], 3)
    yield case('goodbye line', start + [H(4)], 2)
    yield case('button out of range', start + [H(9), H(2)], 2)
    # 99 Woodcutting: the skillcape offer (stage 100), yes/no (101), and the purchase at 1000: exactly one free slot
    # refuses but the coin check still runs and its stage replaces 99; 99,000 coins buy the cape (9807, or 9808 with
    # more than one mastered skill) and the hood (9809).
    offer = start + [H(1)]
    yes = offer + [H(2)]
    yield case('cape offer', start, 1, **MASTER)
    yield case('cape offer options', offer, 2, **MASTER)
    yield case('cape yes', yes, 3, **MASTER)
    yield case('cape bought', yes + [H(1)] + [H(1)] * 4, 4, inventory=COINS, **MASTER)
    yield case('cape bought will do', yes + [H(1), H(1)], 5, inventory=COINS, **MASTER)
    yield case('cape bought farewell', yes + [H(1), H(1), H(1)], 6, inventory=COINS, **MASTER)
    yield case('cape bought trimmed', yes + [H(1)], 4, inventory=COINS, mastered=2, **MASTER)
    yield case('cape bought one other mastered', yes + [H(1)], None, inventory=COINS, mastered=1, **MASTER)
    yield case('cape no coins', yes + [H(1), H(1), H(1), H(1)], 4, inventory={'995': 98999}, **MASTER)
    yield case('cape no coins farewell', yes + [H(1), H(1)], 5, inventory={'995': 98999}, **MASTER)
    yield case('cape one free slot', yes + [H(1), H(1)], 4, inventory=COINS, freeSlots=1, **MASTER)
    yield case('cape one free slot no coins', yes + [H(1), H(1)], 4, freeSlots=1, **MASTER)
    yield case('cape full inventory', yes + [H(1)], None, inventory=COINS, freeSlots=0, **MASTER)
    yield case('cape no', offer + [H(3), H(1), H(4), H(1)], 3, **MASTER)
    yield case('cape no menu', offer + [H(3), H(1)], 4, **MASTER)
    yield case('cape offer button out of range', offer + [H(9), H(2)], 3, **MASTER)
    # Lifecycle around the plugin: not registered, opened without an NPC (args[0] fails before the level is read),
    # closed mid-way, the offer closed.
    yield case('not registered', [TALK], 0)
    yield case('opened without npc', [REGISTER, {'op': 'openId', 'key': NPC}, H(1)], 1)
    yield case('closed then continue', start + [CLOSE, H(2)], None)
    yield case('offer closed then continue', start + [CLOSE, H(1)], None, **MASTER)
    yield case('registered only', [REGISTER], 0)
