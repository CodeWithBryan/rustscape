"""Cases for estate-agent-dialogue: what the original does, recorded by oracle/estate-agent-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, attrs, items, male, ...: see
oracle/dialogue-dsl/Harness.java `world`) plus the kit's (`settings`: null for no settings, `serverName`), the
kit stand-ins' (`inventory`, `bankItems`, `equipment`, `stackable`/`unstackable`, `levels`, `diaryComplete`, the
`skillcape` flag in `bank`), the HouseManager stand-in's `house` ({"location": name, "style": name}) and the
overlay Player's `at` (the player's [x, y, z]). Actions: `register`, `openId` (key, npc), `handle` (c, b: the
Continue packet; option N of an options interface is button N + 1), `close`. `sweep` is the index of an action
whose recorded calls each fail once in turn, or None.
"""

CLASS = 'content.global.skill.construction.EstateAgentDialogue'
NPC = 4247

# Recorded call names the corpus must reach (the generator fails without them): every service of the port.
NEEDED_EVENTS = ['hasHouse', 'houseLocation', 'setHouseLocation', 'houseStyle', 'redecorate', 'createNewHouseAt',
                 'staticLevel', 'contains', 'remove', 'containsItem', 'add', 'diaryComplete', 'finishTask',
                 'location', 'skillcapePurchase', 'newItem', 'closeChatbox']

REGISTER = {'op': 'register', 'class': CLASS}
TALK = {'op': 'openId', 'key': NPC, 'npc': 0}
CLOSE = {'op': 'close'}
RICH = {'995': 1000000}
VARROCK = [3240, 3475, 0]  # region 12854, the Varrock estate agent's
HOUSE = {'location': 'RIMMINGTON', 'style': 'BASIC_WOOD'}


def H(b, c=None):
    action = {'op': 'handle', 'b': b}
    if c is not None:
        action['c'] = c
    return action


def case(name, actions, sweep=None, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', [NPC])
    out.setdefault('stackable', [995])
    out.setdefault('unstackable', [8463])
    return out, sweep


def cases():
    start = [REGISTER, TALK]
    menu = start + [H(1)]
    yield case('greeting', start, 1)
    yield case('greeting without settings', start, None, settings=None)
    yield case('register alone', [REGISTER])
    yield case('unregistered key', [TALK])
    yield case('open without an npc', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': [None]}])
    yield case('open with a string', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': ['x']}])
    # Without a house: buying the starter house.
    yield case('no house menu', menu, 2)
    buy = menu + [H(2), H(1), H(1), H(1)]
    yield case('how to get a house', menu + [H(2), H(1)], None)
    yield case('starter offer', menu + [H(2), H(1), H(1)], None)
    yield case('starter question', buy, None)
    yield case('buy yes', buy + [H(2)], None)
    yield case('buy', buy + [H(2), H(1)], 8, inventory={'995': 1000})
    yield case('buy rich', buy + [H(2), H(1), H(1), H(1)], None, inventory=RICH)
    yield case('buy too poor', buy + [H(2), H(1), H(1)], None, inventory={'995': 999})
    yield case('buy no coins', buy + [H(2), H(1)], None)
    yield case('buy no thanks', buy + [H(3), H(1), H(1)], None)
    yield case('buy option out of range', buy + [H(4), H(1)], None)
    yield case('no house option out of range', menu + [H(4), H(1)], None)
    # Tell me about houses: five lines naming the server twice, then the end.
    about = menu + [H(3)] + [H(1)] * 5
    yield case('about houses', about, 3, serverName='Gielinor', settings={'name': 'Gielinor'})
    yield case('about houses end', about + [H(1)], None)
    yield case('about houses after the end', about + [H(1), H(1)], None)
    yield case('about houses no settings', menu + [H(3), H(1), H(1)], None, settings=None)
    # With a house: five options.
    yield case('house menu', menu, 2, house=HOUSE)
    yield case('house option out of range', menu + [H(7), H(1)], None, house=HOUSE)
    yield case('house about', menu + [H(5)] + [H(1)] * 6, None, house=HOUSE)
    # Moving.
    move = menu + [H(2), H(1), H(1)]
    yield case('move menu', move, None, house=HOUSE)
    for n, name in enumerate(['RIMMINGTON', 'TAVERLY', 'POLLNIVNEACH', 'RELLEKKA']):
        yield case(f'move {name}', move + [H(n + 2), H(1), H(1)], 7 if name == 'TAVERLY' else None, house=HOUSE,
                   inventory=RICH, levels={'22': 99})
    more = move + [H(6)]
    yield case('move more', more, None, house=HOUSE)
    yield case('move brimhaven', more + [H(2), H(1), H(1)], 8, house=HOUSE, inventory=RICH, levels={'22': 40})
    yield case('move yanille', more + [H(3), H(1), H(1)], None, house=HOUSE, inventory=RICH, levels={'22': 50})
    yield case('move previous', more + [H(4), H(3), H(1), H(1)], None, house=HOUSE, inventory=RICH, levels={'22': 10})
    yield case('move back', more + [H(5), H(1)], None, house=HOUSE)
    yield case('move more out of range', more + [H(7), H(1)], None, house=HOUSE)
    yield case('move out of range', move + [H(8), H(1)], None, house=HOUSE)
    yield case('move level too low', move + [H(3), H(1), H(1), H(2), H(1)], None, house=HOUSE, inventory=RICH,
               levels={'22': 9})
    yield case('move yanille level 49', more + [H(3), H(1)], None, house=HOUSE, inventory=RICH, levels={'22': 49})
    yield case('move already there', move + [H(2), H(1), H(1), H(2)], None, house=HOUSE, inventory=RICH)
    yield case('move too poor', move + [H(3), H(1), H(1)], None, house=HOUSE, inventory={'995': 4999},
               levels={'22': 10})
    yield case('move varrock diary', move + [H(3), H(1), H(1)], 7, house=HOUSE, inventory=RICH,
               levels={'22': 10}, at=VARROCK)
    yield case('move varrock diary done', move + [H(3), H(1)], None, house=HOUSE, inventory=RICH,
               levels={'22': 10}, at=VARROCK, diaryComplete=True)
    yield case('move no location', move + [H(3), H(1)], None, house=HOUSE, inventory=RICH, levels={'22': 10},
               noLocation=True)
    # Redecorating.
    deco = menu + [H(3), H(1), H(1)]
    yield case('redecorate menu', deco, None, house=HOUSE)
    for n, name in enumerate(['BASIC_WOOD', 'BASIC_STONE', 'WHITEWASHED_STONE', 'FREMENNIK_STYLE_WOOD']):
        yield case(f'redecorate {name}', deco + [H(n + 2), H(1), H(1)], 7 if name == 'BASIC_STONE' else None,
                   house={'location': 'TAVERLY', 'style': 'FANCY_STONE'}, inventory=RICH, levels={'22': 99})
    dmore = deco + [H(6)]
    yield case('redecorate more', dmore, None, house=HOUSE)
    yield case('redecorate tropical', dmore + [H(2), H(1), H(1)], 8, house=HOUSE, inventory=RICH,
               levels={'22': 40}, at=VARROCK)
    yield case('redecorate fancy', dmore + [H(3), H(1), H(1)], None, house=HOUSE, inventory=RICH, levels={'22': 50})
    yield case('redecorate previous', dmore + [H(4), H(3), H(1), H(1)], None, house=HOUSE, inventory=RICH,
               levels={'22': 10})
    yield case('redecorate back', dmore + [H(5), H(1)], None, house=HOUSE)
    yield case('redecorate out of range', deco + [H(8), H(1)], None, house=HOUSE)
    yield case('redecorate more out of range', dmore + [H(7), H(1)], None, house=HOUSE)
    yield case('redecorate level too low', deco + [H(3), H(1), H(1), H(2)], None, house=HOUSE, inventory=RICH)
    yield case('redecorate already', deco + [H(2), H(1), H(1)], None, house=HOUSE, inventory=RICH)
    yield case('redecorate too poor', deco + [H(3), H(1), H(1)], None, house=HOUSE, inventory={'995': 10},
               levels={'22': 10})
    yield case('redecorate varrock done', deco + [H(3), H(1)], None, house=HOUSE, inventory=RICH, levels={'22': 10},
               at=VARROCK, diaryComplete=True)
    # The guidebook: given, or already held in the inventory, the bank or worn.
    book = menu + [H(4), H(1)]
    yield case('guidebook', book + [H(1)], 4, house=HOUSE)
    yield case('guidebook held', book + [H(1)], None, house=HOUSE, inventory={'8463': 1})
    yield case('guidebook banked', book, 4, house=HOUSE, bankItems={'8463': 1})
    yield case('guidebook worn', book, None, house=HOUSE, equipment={'8463': 1})
    yield case('guidebook full', book, None, house=HOUSE, freeSlots=0, room=0)
    # The skillcape: a master can buy it (Skillcape.purchase's answer), anyone else hears about it.
    cape = menu + [H(6)]
    yield case('skillcape', cape + [H(1), H(1), H(1)], None, house=HOUSE)
    yield case('skillcape level 98', cape + [H(1)], None, house=HOUSE, levels={'22': 98})
    yield case('skillcape master', cape + [H(1), H(1)], 3, house=HOUSE, levels={'22': 99})
    yield case('skillcape buy', cape + [H(1), H(1), H(2), H(1)], 6, house=HOUSE, levels={'22': 99},
               bank={'skillcape': True})
    yield case('skillcape buy refused', cape + [H(1), H(1), H(2), H(1)], None, house=HOUSE, levels={'22': 99})
    yield case('skillcape later', cape + [H(1), H(1), H(3), H(1)], None, house=HOUSE, levels={'22': 99})
    yield case('skillcape out of range', cape + [H(1), H(1), H(4), H(1)], None, house=HOUSE, levels={'22': 99})
    # Closing mid-way.
    yield case('close at the menu', menu + [CLOSE], None, house=HOUSE)
    yield case('close at the offer', buy + [CLOSE, H(2)], None)
