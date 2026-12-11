"""Cases for entrance-guardian-dialogue: what the original does, recorded by oracle/entrance-guardian-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, attrs, items, male, ...: see
oracle/dialogue-dsl/Harness.java `world`) plus the kit's (`settings`, `serverName`, the containers `inventory`,
`bankItems`, `equipment`, `stackable`/`unstackable`, `room`) and the overlay's (oracle/mta-dialogues/stand-ins)
`startedMta` and `pizazz`, and its `actions`. Actions: `register` (class), `openId` (key, npc), `openArgs` (key,
args), `handle` (c, b: the Continue packet; option N is button N + 1), `close`. `sweep` is the index of an action
whose recorded calls each fail once in turn, or None.
"""

CLASS = 'content.minigame.mta.EntranceGuardianDialogue'
NPC = 3097
HAT = '6885'

# Recorded call names the corpus must reach (the generator fails without them).
NEEDED_EVENTS = ['isStartedMta', 'setStartedMta', 'containsItem', 'add', 'groundCreatePlayer', 'GameWorld.settings']


def H(b=1):
    return {'op': 'handle', 'b': b}


def case(name, actions, sweep=None, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', [NPC])
    out.setdefault('unstackable', [6885])
    return out, sweep


def cases():
    start = [{'op': 'register', 'class': CLASS}, {'op': 'openId', 'key': NPC, 'npc': 0}]
    yield case('talk', start, 1)
    yield case('greeting', start + [H()], 2)
    yield case('greeting started', start + [H()], 2, startedMta=True)
    # A new player: the menu (stage 1), "None" ends, "I'm new" runs the story to the hat (stage 14) and the end.
    menu = start + [H(), H()]
    yield case('new menu', menu, 3)
    yield case('none', menu + [H(3), H()], 4)
    yield case('button out of range', menu + [H(9), H()], 4)
    story = menu + [H(2)]
    for n in range(1, 10):
        yield case(f'story page {n}', story + [H()] * n, len(story) + n - 1)
    yield case('the offer', story + [H()] * 10, len(story) + 9)
    hat = story + [H()] * 11  # stage 14: started, the hat given
    yield case('the hat', hat, len(hat) - 1)
    yield case('the hat full', hat, len(hat) - 1, room=0)
    yield case('the hat to the end', hat + [H()] * 7, len(hat) + 5)
    # A started player: the menu of stage 30.
    smenu = start + [H(), H()]
    yield case('started menu', smenu, 3, startedMta=True)
    yield case('started bye', smenu + [H(5), H()], 3, startedMta=True)
    yield case('started out of range', smenu + [H(9), H()], None, startedMta=True)
    # Again: the story to stage 12, where a started player gets stage 40, 41 and the menu back.
    again = smenu + [H(2)] + [H()] * 9
    yield case('again to the hat line', again, len(again) - 1, startedMta=True)
    yield case('again to the menu', again + [H()] * 3, len(again) + 1, startedMta=True)
    # The portals (stage 50) and the five-way menu (stage 51): each room to the menu again, then bye.
    portals = smenu + [H(3), H(), H()]
    yield case('portals', portals, len(portals) - 2, startedMta=True)
    for b, pages in [(2, 5), (3, 7), (4, 5), (5, 6)]:
        yield case(f'portal {b - 1}', portals + [H(b)] + [H()] * pages + [H(6)], len(portals), startedMta=True)
    yield case('portals bye', portals + [H(6), H()], len(portals), startedMta=True)
    yield case('portals out of range', portals + [H(9), H()], None, startedMta=True)
    # The settings' name on stage 73: none (no settings fails the read), another name.
    alch = portals + [H(3), H(), H(), H(), H(), H()]
    yield case('alchemy no settings', alch, len(alch) - 1, startedMta=True, settings=None)
    yield case('alchemy server name', alch, len(alch) - 1, startedMta=True, serverName='Gielinor')
    # The progress hat (stage 100): held in the inventory, the bank or worn; or none, then a new one.
    about = smenu + [H(4), H()]
    yield case('hat in inventory', about + [H(), H(), H(), H()], len(about) - 1, startedMta=True, inventory={HAT: 1})
    yield case('hat in bank', about, len(about) - 1, startedMta=True, bankItems={HAT: 1})
    yield case('hat worn', about, len(about) - 1, startedMta=True, equipment={HAT: 1})
    yield case('no hat', about, len(about) - 1, startedMta=True)
    yield case('no hat again', about + [H(), H(), H()], len(about) + 1, startedMta=True)
    yield case('no hat again full', about + [H(), H()], len(about) + 1, startedMta=True, room=0)
    # Lifecycle.
    yield case('not registered', start[1:], 0)
    yield case('opened without npc', [start[0], {'op': 'openId', 'key': NPC}, H()], 2)
    yield case('closed then continue', menu + [{'op': 'close'}, H()], None)
