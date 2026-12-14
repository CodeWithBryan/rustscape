"""Cases for blast-furnace-foreman-dialogue: what the original does, recorded by oracle/blast-furnace-foreman-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, attrs, items, male, ...: see
oracle/dialogue-dsl/Harness.java `world`) plus the kit's (`settings`: null for no settings, `serverName`)
and its `actions`. Actions: `register` (class: the scanned name), `openId` (key, npc: an index into npcs),
`handle` (c: interface, b: button, the Continue packet; option N of an options interface is button N + 1),
`close` and the other dialogue-dsl actions. `sweep` is the index of an action whose recorded calls each fail
once in turn, or None.

Every path through the foreman's stages is walked one Continue at a time: each prefix of a path is a case, its last
action swept. The port's overlay (stand-ins/) records setComponentVisibility and submitIndividualPulse, and runs each
submitted pulse twice (the flashing of the plan scroll's parts, interface 29).
"""

CLASS = 'content.region.misc.keldagrim.dialogue.BlastFurnaceForemanDialogue'
NPC = 2553

# Recorded call names the corpus must reach (the generator fails without them).
NEEDED_EVENTS = ['ContentAPI.openInterface', 'ContentAPI.closeInterface', 'ContentAPI.submitIndividualPulse',
                 'ContentAPI.setComponentVisibility']

REGISTER = {'op': 'register', 'class': CLASS}
TALK = {'op': 'openId', 'key': NPC, 'npc': 0}
CLOSE = {'op': 'close'}


def H(b=1, c=None):
    """The Continue packet: interp.handle(c, b). Option N of an options interface is button N + 1."""
    action = {'op': 'handle', 'b': b}
    if c is not None:
        action['c'] = c
    return action


def O(n):
    """Option n (1-based) of the options shown."""
    return H(n + 1)


def C(n=1):
    return [H()] * n


# The menus, each reached from the start.
GREETING = [REGISTER, TALK]
FIRST = GREETING + C()                       # stage 1: What? / Okay.
WORK = FIRST + [O(1)] + C(2)                 # stage 3: the four questions
WHAT_IS = WORK + [O(1)] + C(3)               # stage 7, after 5 and 6
PLAN = WORK + [O(2)] + C(8)                  # stage 17, after the plan scroll (10 to 16)
PAY = PLAN + [O(1)] + C(4)                   # stage 23, after 20 to 22
PAID = PAY + [O(1)] + C(3)                   # stage 27, after 25 and 26
LABOUR = PAID + [O(3)] + C(3)                # stage 33, after 30 to 32
SMELT = WORK + [O(3)] + C(2)                 # stage 41, after 40

# Each path, walked a Continue at a time past the menu it starts from, to the end and one more.
PATHS = [
    ('okay', FIRST, [O(2)] + C(2)),
    ('what is it', WORK, [O(1)] + C(3)),
    ('what is it then help', WHAT_IS, [O(1)] + C(2)),
    ('what is it then smelt', WHAT_IS, [O(2)] + C(2)),
    ('what is it then leave', WHAT_IS, [O(3)] + C(3)),
    ('plan', WORK, [O(2)] + C(8)),
    ('plan get to work', PLAN, [O(2)] + C(3)),
    ('plan leave', PLAN, [O(3)] + C(3)),
    ('pay', PLAN, [O(1)] + C(4)),
    ('pay get to work', PAY, [O(2)] + C(3)),
    ('pay leave', PAY, [O(3)] + C(3)),
    ('paid', PAY, [O(1)] + C(3)),
    ('paid get to work', PAID, [O(1)] + C(3)),
    ('paid leave', PAID, [O(2)] + C(3)),
    ('labour', PAID, [O(3)] + C(4)),
    ('labour get to work', LABOUR, [O(1)] + C(3)),
    ('labour leave', LABOUR, [O(2)] + C(3)),
    ('smelt', WORK, [O(3)] + C(2)),
    ('smelt level 60', SMELT, [O(1)] + C(4)),
    ('smelt no level 60', SMELT, [O(2)] + C(3)),
    ('leave', WORK, [O(4)] + C(3)),
]


def case(name, actions, sweep=None, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', [NPC])
    return out, sweep


def cases():
    yield case('greeting', GREETING, 1)
    yield case('first menu', FIRST, 2)
    for name, start, steps in PATHS:
        for n in range(1, len(steps) + 1):
            actions = start + steps[:n]
            yield case('%s %d' % (name, n), actions, len(actions) - 1)
    # Buttons that are no option, and other packets on a menu.
    yield case('menu button out of range', WORK + [H(6), O(4), H()], len(WORK) + 1)
    yield case('menu any interface', FIRST + [H(2, 230)], len(FIRST))
    # Closing mid-plan: the flashing pulse is not stopped by the dialogue's close.
    yield case('plan closed', WORK + [O(2)] + C(3) + [CLOSE, H()], None)
    yield case('talk again', PLAN + [O(3), H(), TALK, H()], None)
    # Lifecycle around the plugin.
    yield case('not registered', [TALK], 0)
    yield case('registered only', [REGISTER], 0)
    yield case('unregistered id', [REGISTER, {'op': 'openId', 'key': 2554, 'npc': 0}], 1, npcs=[2554])
    yield case('opened without npc', [REGISTER, {'op': 'openId', 'key': NPC}], 1)
    yield case('closed then continue', [REGISTER, TALK, CLOSE, H()], None)
    yield case('female', PLAN + [O(2), H()], None, male=False)
