"""Cases for banana-crate-dialogue: what the original BananaCrateDialogue and PortSarimPlugin do, recorded by
oracle/banana-crate-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, inventory, freeSlots, attrs, at, draws, ...)
plus the quest kit's `questClasses` (none: Dragon Slayer's class is not compiled here) and its `actions`:
`register`, `openId` (the crate dialogue by its key), `handle` (Continue; an option is its button),
`registerOption` (PortSarimPlugin.newInstance), `option` (an NPC's), `sceneryOption` and `pulse` (a submitted pulse run once,
by its index). `sweep` is the index of an action whose recorded calls each fail once in turn, or None.
"""

CLASS = 'content.region.karamja.handlers.BananaCrateDialogue'
PLUGIN = 'content.region.asgarnia.portsarim.handlers.PortSarimPlugin'
KEY = 9682749
BANANA, RUM = 1963, 431

NEEDED_EVENTS = ['sceneryHandlerPut', 'npcHandlerPut', 'submitPulse', 'lock', 'sendChat', 'RANDOM.nextInt',
                 'animate', 'removeAttribute', 'location', 'teleportLocation']

REGISTER = {'op': 'register', 'class': CLASS}
OPEN = {'op': 'openId', 'key': KEY}
OPTION = {'op': 'registerOption', 'class': PLUGIN}


def H(b=1):
    return {'op': 'handle', 'b': b}


def O(n):
    return H(n + 1)


def scenery(id, option, at=(3014, 3204, 0)):
    return {'op': 'sceneryOption', 'id': id, 'option': option, 'at': list(at)}


def npc(option, i=0):
    return {'op': 'option', 'npc': i, 'option': option}


def pulse(i=0):
    return {'op': 'pulse', 'i': i}


def case(name, actions, sweep=None, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', [2704])
    out.setdefault('unstackable', [BANANA, RUM])
    return out, sweep


def cases():
    # BananaCrateDialogue.
    yield case('crate: options', [REGISTER, OPEN], 1)
    yield case('crate: yes', [REGISTER, OPEN, O(1)], 2)
    yield case('crate: yes, full pack', [REGISTER, OPEN, O(1)], 2, freeSlots=0)
    yield case('crate: no', [REGISTER, OPEN, O(2)], 2)
    yield case('crate: unknown button', [REGISTER, OPEN, H(9)], 2)
    yield case('crate: yes, then Continue', [REGISTER, OPEN, O(1), H()], 3)
    # PortSarimPlugin.newInstance and each option.
    yield case('plugin: registration', [OPTION], 0)
    crate = [REGISTER, OPTION, scenery(2071, 'search')]
    yield case('search: bananas', crate, 2)
    yield case('search: bananas, the pulse', crate + [pulse()], 3)
    yield case('search: bananas, the pulse, take one', crate + [pulse(), O(1)], 4)
    yield case('search: dialogue not registered', [OPTION, scenery(2071, 'search'), pulse()], 2)
    yield case('search: full pack', crate, 2, freeSlots=0)
    for name, attrs in [('rum', {'wydin-rum': True}), ('rum and stash', {'wydin-rum': True, 'stashed-rum': True}),
                        ('rum false', {'wydin-rum': False})]:
        yield case(f'search: {name}, the pulse', crate + [pulse()], 3, attrs=attrs)
    yield case('search: twice', crate + [scenery(2071, 'search'), pulse(1)], 4)
    for roll in (0, 1, 2, 3):
        yield case(f'guard: talk-to, mumble {roll}', [OPTION, npc('talk-to')], 1, draws=[roll])
    yield case('guard: the pulse', [OPTION, npc('talk-to'), pulse()], 2)
    yield case('guard: on a scenery', [OPTION, scenery(2071, 'talk-to')], 1)
    for door in (9565, 9563):
        yield case(f'door {door}: open', [OPTION, scenery(door, 'open')], 1)
    for y in (3187, 3186, 3188):
        yield case(f'door 9565: pick-lock at y {y}', [OPTION, scenery(9565, 'pick-lock')], 1, at=[3012, y, 0])
    yield case('door 9563: pick-lock', [OPTION, scenery(9563, 'pick-lock')], None, at=[3012, 3180, 0])
    yield case('cavern: enter', [OPTION, scenery(33174, 'enter')], 1)
    yield case('cavern: exit', [OPTION, scenery(33173, 'exit')], 1)
    for monk in (2728, 657, 658):
        yield case(f'monk {monk}: take-boat', [OPTION, npc('take-boat')], 1, npcs=[monk])
    yield case('monk: take-boat on a scenery', [OPTION, scenery(2071, 'take-boat')], 1)
    yield case('wormbrain: attack, quest missing', [OPTION, npc('attack')], 1, npcs=[745])
