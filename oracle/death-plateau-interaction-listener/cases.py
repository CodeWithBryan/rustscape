"""Cases for death-plateau-interaction-listener: what the original DeathPlateauInteractionListener, the
DeathPlateauDoorDialogueFile and IOUNoteDialogueFile it opens, and SecretWayLocation do, recorded by its generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, attrs, items, inventory, the bank's `remove`
flag that answers removeItem, `ground` items [id, x, y, z, uidMatches, dropper]) plus the quest kit's `questClasses`
(DeathPlateau, registered through ClassScanner's QUEST branch) and `questStages`, the listener kit's `scenery`
([id, x, y, z] per scenery node) and its `actions`: `define` (class), `at` (the player's location), `interact` (type,
id, option, node), `use` (type, usedId, withId, used, with), the dialogue kit's `handle` (a Continue in the file the
handler opened), `mapArea` (class, call: `borders`, or `enter`/`leave` with a node), `iface` (call: `define` with a
class, `open`, `close` or `button` on a component) and the kit's `pulse` (the i-th pulse submitted, pulsed once). A node is ["npc", i],
["scenery", i], ["item", i] or ["player"]. `sweep` is the index of an action whose recorded calls each fail once in
turn, or None.
"""

CLASS = 'content.region.asgarnia.burthorpe.quest.deathplateau.DeathPlateauInteractionListener'
AREA = 'content.region.asgarnia.burthorpe.quest.deathplateau.SecretWayLocation'
QUEST = 'content.region.asgarnia.burthorpe.quest.deathplateau.DeathPlateau'
INDEX = 44            # DeathPlateau's index
ITEM, SCENERY = 0, 1  # IntType ordinals

HAROLD_DOOR, TENZING_DOOR, LARGE_DOOR = 3747, 3745, 3743
MECHANISMS = [3676, 3677]
BALLS = [3109, 3110, 3111, 3112, 3113]  # red, blue, yellow, purple, green
IOU, COMBINATION = 3103, 3102
# The order the listener checks: (ball, the plate it must lie on).
ORDER = [(3109, [2894, 3563, 0]), (3110, [2894, 3562, 0]), (3111, [2895, 3562, 0]), (3112, [2895, 3563, 0]),
         (3113, [2895, 3564, 0])]

# Recorded call names the corpus must reach (the generator fails without them).
NEEDED_EVENTS = ['submitPulse', 'hidden', 'itemOn', 'anim', 'kotlinRandomRange', 'listen.add', 'listen.addUses', 'handleAutowalkDoor', 'getScenery', 'listen.run', 'groundCreate',
                 'groundItem', 'apiMessage', 'removeItem', 'setVarp']

DEFINE = {'op': 'define', 'class': CLASS}
DICE_CLASS = 'content.region.asgarnia.burthorpe.quest.deathplateau.DiceGameInterfaceListener'
DICE = 99
# InterfaceListeners is a Kotlin object: a registration outlives its case in the JVM, so every dice case defines first.
DICE_DEFINE = {'op': 'iface', 'call': 'define', 'class': DICE_CLASS}


def iface(call, button=None, opcode=155, slot=-1, item=-1):
    """InterfaceListeners.runOpen, runClose or run (button) on a new Component(99)."""
    out = {'op': 'iface', 'call': call, 'component': DICE}
    if call == 'button':
        out.update(button=button, opcode=opcode, slot=slot, item=item)
    return out


def pulse(i, times=1):
    """The i-th pulse the Pulser was given, pulsed `times` times (a tick each)."""
    return [{'op': 'pulse', 'i': i}] * times


def H(b=1):
    return {'op': 'handle', 'b': b}


def C(n):
    """n Continues."""
    return [H()] * n


def at(x, y, z):
    return {'op': 'at', 'at': [x, y, z]}


def open_door(i=0, door=None):
    return {'op': 'interact', 'type': SCENERY, 'id': door, 'option': 'open', 'node': ['scenery', i]}


def read(item, i=0):
    return {'op': 'interact', 'type': ITEM, 'id': item, 'option': 'read', 'node': ['item', i]}


def put(ball, mechanism, item=0, scenery=0):
    return {'op': 'use', 'type': SCENERY, 'usedId': ball, 'withId': mechanism, 'used': ['item', item],
            'with': ['scenery', scenery]}


def area(call, node=None, logout=False):
    out = {'op': 'mapArea', 'class': AREA, 'call': call}
    if node is not None:
        out['node'] = node
    if call == 'leave':
        out['logout'] = logout
    return out


def case(name, actions, sweep=None, stage=0, remove=True, registered=True, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', [1078])
    out['bank'] = {'remove': remove}
    out.setdefault('unstackable', BALLS + [IOU, COMBINATION])
    out['questClasses'] = [QUEST] if registered else []
    out['questStages'] = {str(INDEX): stage}
    return out, sweep


def ground(*balls):
    """The balls already lying on the plates, as the order wants them unless given as (ball, location)."""
    where = dict(ORDER)
    out = []
    for b in balls:
        ball, loc = b if isinstance(b, tuple) else (b, where[b])
        out.append([ball, *loc, False, None])
    return out


def cases():
    yield case('registration', [DEFINE], 0)
    yield case('defined twice', [DEFINE, DEFINE])
    yield case('before registration', [open_door(door=HAROLD_DOOR), read(IOU), put(3109, 3676)],
               scenery=[[HAROLD_DOOR, 2906, 3542, 1]], items=[[IOU, 1], [3109, 1]])

    # Harold's door (3747): from the three tiles in front of it the knock (file 1), else straight through.
    harold = dict(scenery=[[HAROLD_DOOR, 2906, 3542, 1], [HAROLD_DOOR, 2906, 3543, 1]])
    for x, y, z in [(2906, 3543, 1), (2905, 3543, 1), (2907, 3543, 1)]:
        walk = [DEFINE, at(x, y, z), open_door(door=HAROLD_DOOR)]
        yield case(f'Harold\'s door from {x}, {y}', walk, 2, **harold)
        yield case(f'Harold\'s door from {x}, {y}: in', walk + C(2), 4, **harold)
        yield case(f'Harold\'s door from {x}, {y}: after', walk + C(3), None, **harold)
    for x, y, z in [(2906, 3542, 1), (2904, 3543, 1), (2908, 3543, 1), (2906, 3543, 0), (2906, 3544, 1)]:
        yield case(f'Harold\'s door from {x}, {y}, {z}', [DEFINE, at(x, y, z), open_door(door=HAROLD_DOOR)], 2,
                   **harold)
    yield case('Harold\'s door: the inner door missing', [DEFINE, at(2906, 3543, 1), open_door(door=HAROLD_DOOR)] + C(2),
               4, scenery=[[HAROLD_DOOR, 2906, 3542, 1]])
    yield case('Harold\'s door: the knock twice', [DEFINE, at(2906, 3543, 1), open_door(door=HAROLD_DOOR),
                                                  open_door(door=HAROLD_DOOR)] + C(2), None, **harold)

    # Tenzing's doors (3745): the first (2823, 3555), the chicken pen (2820, 3558), another.
    tenzing = dict(scenery=[[TENZING_DOOR, 2823, 3555, 0], [TENZING_DOOR, 2820, 3558, 0], [TENZING_DOOR, 2830, 3560, 0]])
    for stage in [0, 5, 19, 20, 21, 24, 25, 26, 99, 100]:
        first = [DEFINE, open_door(0, TENZING_DOOR)]
        yield case(f'Tenzing\'s door at {stage}', first, 1, stage=stage, **tenzing)
        yield case(f'Tenzing\'s door at {stage}: on', first + C(4), 5 if stage == 20 else None, stage=stage, **tenzing)
        yield case(f'Tenzing\'s door at {stage}: after', first + C(5), None, stage=stage, **tenzing)
        pen = [DEFINE, open_door(1, TENZING_DOOR)]
        yield case(f'the chicken pen at {stage}', pen, 1, stage=stage, **tenzing)
        yield case(f'the chicken pen at {stage}: on', pen + C(2), None, stage=stage, **tenzing)
    for stage in [20, 25]:
        yield case(f'Tenzing\'s door at {stage}: each step', [DEFINE, open_door(0, TENZING_DOOR), H(), H(), H(), H()],
                   5, stage=stage, **tenzing)
    yield case('another of Tenzing\'s doors', [DEFINE, open_door(2, TENZING_DOOR)], 1, **tenzing)
    yield case('Tenzing\'s door at 0: unregistered', [DEFINE, open_door(0, TENZING_DOOR)] + C(2), 1, registered=False,
               **tenzing)

    # The IOU (3103): read at stages 15 and 16 (the combination found), else nothing.
    iou = dict(items=[[IOU, 1], [COMBINATION, 1]], inventory={str(IOU): 1})
    for stage in [0, 14, 15, 16, 17, 100]:
        walk = [DEFINE, read(IOU)]
        yield case(f'the IOU at {stage}', walk, 1, stage=stage, **iou)
        yield case(f'the IOU at {stage}: on', walk + C(2), 3 if stage in (15, 16) else None, stage=stage, **iou)
        yield case(f'the IOU at {stage}: found', walk + C(3), 4 if stage in (15, 16) else None, stage=stage, **iou)
        yield case(f'the IOU at {stage}: the combination read', walk + C(4), 5 if stage in (15, 16) else None,
                   stage=stage, **iou)
        yield case(f'the IOU at {stage}: after', walk + C(5), None, stage=stage, **iou)
    yield case('the IOU at 15: not removed', [DEFINE, read(IOU)] + C(3), 4, stage=15, remove=False, **iou)
    yield case('the IOU at 15: not removed, again', [DEFINE, read(IOU)] + C(5), None, stage=15, remove=False, **iou)
    yield case('the IOU at 15: unregistered', [DEFINE, read(IOU)] + C(4), 1, stage=15, registered=False, **iou)
    yield case('the IOU twice', [DEFINE, read(IOU), read(IOU)] + C(4), None, stage=15, **iou)

    # The combination (3102): the scroll on interface 222.
    yield case('the combination', [DEFINE, read(COMBINATION)], 1, items=[[COMBINATION, 1]])
    yield case('the combination twice', [DEFINE, read(COMBINATION), read(COMBINATION)], None, items=[[COMBINATION, 1]])
    yield case('another option', [DEFINE, {'op': 'interact', 'type': ITEM, 'id': COMBINATION, 'option': 'drop',
                                           'node': ['item', 0]}], None, items=[[COMBINATION, 1]])

    # The stone balls on the stone mechanisms: each ball placed (removed, then made a ground item at the plate's
    # location), then the order check (every ball on its plate) and, at stage 16, the door unlocked (stage 19).
    plates = [[m, x, y, z] for (_, (x, y, z)), m in zip(ORDER, [3676, 3676, 3677, 3677, 3676])]
    for b, ball in enumerate(BALLS):
        for m, mech in enumerate(MECHANISMS):
            yield case(f'ball {ball} on {mech}', [DEFINE, put(ball, mech, scenery=m)], 1, stage=16,
                       items=[[ball, 1]], inventory={str(ball): 1}, scenery=[[3676, 2894, 3563, 0], [3677, 2895, 3563, 0]])
    others = lambda last: [x for x in BALLS if x != last]
    for stage in [15, 16, 17, 19]:
        last, loc = ORDER[4]
        yield case(f'the order at {stage}', [DEFINE, put(last, 3676)], 1, stage=stage, items=[[last, 1]],
                   scenery=[[3676, *loc]], ground=ground(*BALLS))
    yield case('the order at 16: unregistered', [DEFINE, put(3113, 3676)], 1, stage=16, registered=False,
               items=[[3113, 1]], scenery=[[3676, 2895, 3564, 0]], ground=ground(*BALLS))
    yield case('the order at 16: the ball kept', [DEFINE, put(3113, 3676)], 1, stage=16, remove=False,
               items=[[3113, 1]], scenery=[[3676, 2895, 3564, 0]], ground=ground(*BALLS))
    for missing in BALLS:
        yield case(f'the order at 16 without {missing}', [DEFINE, put(3109, 3676)], 1, stage=16, items=[[3109, 1]],
                   scenery=[[3676, 2894, 3563, 0]], ground=ground(*others(missing)))
    yield case('the order at 16: red and blue swapped', [DEFINE, put(3113, 3676)], 1, stage=16, items=[[3113, 1]],
               scenery=[[3676, 2895, 3564, 0]],
               ground=ground((3109, [2894, 3562, 0]), (3110, [2894, 3563, 0]), 3111, 3112, 3113))
    yield case('the order at 16: green on the free plate', [DEFINE, put(3113, 3676)], 1, stage=16, items=[[3113, 1]],
               scenery=[[3676, 2894, 3564, 0]],
               ground=ground(3109, 3110, 3111, 3112, (3113, [2894, 3564, 0])))
    yield case('the order at 16: twice', [DEFINE, put(3113, 3676), put(3113, 3676)], None, stage=16, items=[[3113, 1]],
               scenery=[[3676, 2895, 3564, 0]], ground=ground(*BALLS))
    yield case('another item on a mechanism', [DEFINE, put(IOU, 3676)], None, items=[[IOU, 1]],
               scenery=[[3676, 2894, 3563, 0]])

    # The large door (3743): through past stage 16, else locked.
    for stage in [0, 15, 16, 17, 19, 100]:
        yield case(f'the large door at {stage}', [DEFINE, open_door(door=LARGE_DOOR)], 1, stage=stage,
                   scenery=[[LARGE_DOOR, 2878, 3573, 0]])
    yield case('the large door: unregistered', [DEFINE, open_door(door=LARGE_DOOR)], 1, registered=False,
               scenery=[[LARGE_DOOR, 2878, 3573, 0]])

    # SecretWayLocation: its borders, a player entering at each stage band (stage 25: the line and stage 26), an NPC.
    yield case('the secret way\'s borders', [area('borders')])
    for stage in [0, 24, 25, 26, 100]:
        yield case(f'the secret way at {stage}', [area('enter', ['player'])], 0, stage=stage)
        yield case(f'the secret way at {stage}: on', [area('enter', ['player'])] + C(1), None, stage=stage)
    yield case('the secret way at 25: unregistered', [area('enter', ['player'])], 0, stage=25, registered=False)
    yield case('the secret way at 25: twice', [area('enter', ['player']), area('enter', ['player'])], None, stage=25)
    yield case('the secret way: an NPC', [area('enter', ['npc', 0])], None, stage=25)
    yield case('the secret way: left', [area('leave', ['player'], True)], None, stage=25)

    # DiceGameInterfaceListener (interface 99): opened with each stake (the coin stack it shows) and each roll
    # (Kotlin's (1..5).random() from the case's draws: Harold's two, then the player's two, again on a tie up to five
    # more times), Harold's roll pulse to its end and past it, the player's roll (button 10) with a win, a loss or no
    # win state, the close button (12: no callback stored; HaroldDialogueFile's corpus invokes its callback), another
    # button, the close listener, and the buttons before any roll.
    win, lose = [0, 0, 4, 4], [4, 4, 0, 0]
    yield case('the dice game: registration', [DICE_DEFINE], 0)
    for wager in [None, 1, 2, 3, 4, 5, 6, 24, 25, 99, 100, 249, 250, 999, 1000, 9999, 10000]:
        attrs = {} if wager is None else {'deathplateau:wager': wager}
        yield case(f'the dice game opened, stake {wager}', [DICE_DEFINE, iface('open')], 1, attrs=attrs, kdraws=win)
    for name, draws in [('a win', win), ('a loss', lose), ('a tie, then a win', [0, 0, 0, 0] + win),
                        ('ties throughout', [1, 2, 2, 1] * 6), ('ties, then a loss', [0, 1, 1, 0] * 5 + lose),
                        ('the highest', [4, 3, 4, 4])]:
        opened = [DICE_DEFINE, iface('open')]
        yield case(f'the dice game: {name}', opened, 1, attrs={'deathplateau:wager': 100}, kdraws=draws)
        yield case(f'the dice game: {name}, Harold rolls', opened + pulse(0, 8), 2 + 1, attrs={'deathplateau:wager': 100},
                   kdraws=draws)
        yield case(f'the dice game: {name}, Harold\'s fourth tick', opened + pulse(0, 5), 2 + 4,
                   attrs={'deathplateau:wager': 100}, kdraws=draws)
        rolled = opened + pulse(0, 8) + [iface('button', 10)]
        yield case(f'the dice game: {name}, your roll', rolled, 10, attrs={'deathplateau:wager': 100}, kdraws=draws)
        yield case(f'the dice game: {name}, your roll ends', rolled + pulse(1, 8), 11 + 7,
                   attrs={'deathplateau:wager': 100}, kdraws=draws)
        yield case(f'the dice game: {name}, closed', rolled + pulse(1, 8) + [iface('button', 12), iface('close')], 19,
                   attrs={'deathplateau:wager': 100}, kdraws=draws)
    yield case('the dice game: a pulse past its end', [DICE_DEFINE, iface('open')] + pulse(0, 10), 10,
               attrs={'deathplateau:wager': 5}, kdraws=lose)
    yield case('the dice game: rolled before opening', [DICE_DEFINE, iface('button', 10)] + pulse(0, 8), 1)
    yield case('the dice game: rolled with the dice set', [DICE_DEFINE, iface('button', 10)] + pulse(0, 8), 1 + 7,
               attrs={'deathplateau:player1': 3, 'deathplateau:player2': 5, 'deathplateau:winstate': True})
    yield case('the dice game: rolled without a win state', [DICE_DEFINE, iface('button', 10)] + pulse(0, 8), 1 + 7,
               attrs={'deathplateau:player1': 3, 'deathplateau:player2': 5})
    yield case('the dice game: Harold\'s dice unset', [DICE_DEFINE, iface('button', 10)] + pulse(0, 8), None,
               attrs={'deathplateau:harold1': 3, 'deathplateau:player1': 2})
    yield case('the dice game: closed at once', [DICE_DEFINE, iface('button', 12)], 1)
    yield case('the dice game: another button', [DICE_DEFINE, iface('button', 5), iface('button', 11, 196, 3, 995)], 1)
    yield case('the dice game: the close listener', [DICE_DEFINE, iface('close')], 1)
