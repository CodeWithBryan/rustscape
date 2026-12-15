"""Cases for wizard-korvak-dialogue: what the original does, recorded by its generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, attrs, items, ...) plus the kit's (`shop`,
`settings`, ...) and the listener kit's (`scenery`: [id, x, y, z] per scenery node) and its `actions`: `define`
(class), `interact` (type, id, option, node), `use` (type, usedId, withId, used, with), `equip` (id, node, equip),
`dest` (type, id, option, node), and the dialogue kit's and dialogue-dsl's actions (oracle/content-kit/ListenerOps.java).
A node is ["npc", i], ["scenery", i], ["item", i] or ["player"]. `sweep` is the index of an action whose recorded calls
each fail once in turn, or None.
"""

CLASS = 'content.region.misthalin.wiztower.handlers.rcguild.WizardKorvakDialogue'

# Recorded call names the corpus must reach (the generator fails without them).
NEEDED_EVENTS = ['listen.addIds', 'ContentAPI.inInventory', 'ContentAPI.hasAnItem', 'pouchManager.repair', 'removeItem',
                 'ContentAPI.removeItem', 'ContentAPI.addItem', 'ContentAPI.hasSpaceFor', 'ContentAPI.freeSlots',
                 'ContentAPI.amountInInventory', 'apiMessage', 'ContentAPI.getAttribute']

DEFINE = {'op': 'define', 'class': CLASS}


NPC_TYPE = 2  # IntType.NPC ordinal
KORVAK = 8029
COINS, OMNI, TIARA, RC_STAFF = 995, 13649, 5525, 13629
MEDIUM, MEDIUM_D, LARGE, LARGE_D, GIANT, GIANT_D = 5510, 5511, 5512, 5513, 5514, 5515
UNSTACKABLE = [OMNI, TIARA, RC_STAFF, MEDIUM, MEDIUM_D, LARGE, LARGE_D, GIANT, GIANT_D, 13655, 13642]
TALK = [DEFINE, {'op': 'interact', 'type': NPC_TYPE, 'id': KORVAK, 'option': 'talk-to', 'node': ['npc', 0]}]
# Talk-to, then the three opening pages: the options are shown.
OPEN = TALK + [{'op': 'handle', 'b': 1}] * 3
MED_ATTR = '/save:med-pouch-obtained'  # read with its prefix (ContentAPI getAttribute)


def H(*bs):
    return [{'op': 'handle', 'b': b} for b in bs]


def C(n=1):
    return H(*[1] * n)


def case(name, actions, sweep=None, **world):
    out = dict(name=name, actions=actions)
    out.setdefault('npcs', [KORVAK])
    out.setdefault('inventory', {})
    out.setdefault('stackable', [COINS])
    out.setdefault('unstackable', UNSTACKABLE)
    out.setdefault('bank', {'remove': True})  # the dialogue-dsl adapter's removeItem(player, Item) answer
    out.update(world)
    return out, sweep


def inv(*pairs):
    return {str(i): n for i, n in pairs}


# The options without the omni-talisman: 2 pouch, 3 jumpy, 4 never mind; with it: 2 pouch, 3 omni, 4 jumpy, 5 never mind.
# A two-option list's buttons are 2 and 3, three options 2 to 4 (the interpreter's option buttons).
# After "pouch" with nothing to repair: the "sell 1" page, then sell (2) or never mind (3).
SELL = OPEN + H(2) + C(2) + H(2) + C(1)            # the "sell" exec has run (med pouch or really buy shown)
BUY = SELL + C(1)                                    # "really buy": the title options are shown
REPAIR = OPEN + H(2) + C(6)                          # the repair pages, then [really repair, sell]
REALLY = REPAIR + H(2) + C(2)                        # "Very well", then [large, giant, never mind]


def cases():
    yield case('registration', [DEFINE], 0)
    yield case('talk', TALK, 1)
    yield case('options without omni', OPEN, len(OPEN) - 1)
    yield case('options with omni', OPEN, len(OPEN) - 1, inventory=inv((OMNI, 1)))
    yield case('jumpy', OPEN + H(3) + C(14), None)
    yield case('jumpy with omni', OPEN + H(4) + C(14), None, inventory=inv((OMNI, 1)))
    yield case('never mind', OPEN + H(4) + C(2), None)
    yield case('never mind with omni', OPEN + H(5) + C(2), None, inventory=inv((OMNI, 1)))
    # Pouch, nothing to repair: the sale.
    yield case('pouch nothing to repair', OPEN + H(2) + C(1), len(OPEN) + 1)
    yield case('sell never mind', OPEN + H(2) + C(2) + H(3) + C(2), None)
    # The free medium pouch: never owned one anywhere, and obtained before.
    yield case('medium replaced', SELL + C(1), len(SELL) - 1, attrs={MED_ATTR: True})
    yield case('medium replaced give', SELL + C(1), len(SELL), attrs={MED_ATTR: True})
    yield case('medium replaced full', SELL + C(2), len(SELL), attrs={MED_ATTR: True}, freeSlots=0)
    yield case('medium never obtained', SELL + C(1), len(SELL) - 1)
    yield case('medium in bank', SELL + C(1), len(SELL) - 1, attrs={MED_ATTR: True}, bankItems=inv((MEDIUM, 1)))
    yield case('medium degraded worn', SELL + C(1), len(SELL) - 1, attrs={MED_ATTR: True},
               equipment=inv((MEDIUM_D, 1)))
    yield case('medium in the inactive bank', SELL + C(1), len(SELL) - 1, attrs={MED_ATTR: True},
               bankSecondary=inv((MEDIUM_D, 1)))
    yield case('medium in the inactive primary', SELL + C(1), len(SELL) - 1, attrs={MED_ATTR: True},
               useSecondaryBank=True, bankItems=inv((MEDIUM, 1)))
    # Buying a large pouch (2) or a giant pouch (3).
    for which, (new, old), price in [(2, (LARGE, LARGE_D), 25000), (3, (GIANT, GIANT_D), 50000)]:
        label = 'large' if which == 2 else 'giant'
        buy = BUY + H(which) + C(1)
        sweep = len(buy) - 1
        yield case(f'buy {label} with coins', buy + C(1), sweep, inventory=inv((COINS, price + 100)))
        yield case(f'buy {label} exact coins full', buy + C(1), sweep, inventory=inv((COINS, price)), freeSlots=0)
        yield case(f'buy {label} exact coins room', buy, sweep, inventory=inv((COINS, price)))
        yield case(f'buy {label} exact coins full no remove', buy, sweep, inventory=inv((COINS, price)), freeSlots=0,
                   bank={'remove': False})
        yield case(f'buy {label} no remove', buy, sweep, inventory=inv((COINS, price + 1)), bank={'remove': False})
        yield case(f'buy {label} no room', buy, sweep, inventory=inv((COINS, price + 1)), freeSlots=0)
        yield case(f'buy {label} poor', buy, sweep, inventory=inv((COINS, price - 1)))
        yield case(f'buy {label} owned', buy + C(2), sweep, inventory=inv((COINS, price)), bankItems=inv((new, 1)))
        yield case(f'buy {label} degraded owned', buy + C(1), sweep, bankSecondary=inv((old, 1)))
    yield case('buy close', BUY + [{'op': 'close'}] + C(1), None)
    # Repairing: a degraded large or giant pouch in the inventory.
    for held in [LARGE_D, GIANT_D]:
        yield case(f'repair pages {held}', REPAIR, len(OPEN) + 1, inventory=inv((held, 1)))
    for which, pouch, price, label in [(2, LARGE_D, 9000, 'large'), (3, GIANT_D, 12000, 'giant')]:
        go = REALLY + H(which) + C(1)
        for remove in [True, False]:
            for repaired in [True, False]:
                yield case(f'repair {label} remove {remove} repaired {repaired}', go + C(2), len(go),
                           inventory=inv((pouch, 1), (COINS, price)), bank={'remove': remove}, pouchRepair=repaired)
        yield case(f'repair {label} poor', go + C(2), len(go) - 1, inventory=inv((pouch, 1), (COINS, price - 1)))
        yield case(f'repair {label} other pouch', go + C(2), len(go) - 1,
                   inventory=inv((LARGE_D if pouch == GIANT_D else GIANT_D, 1), (COINS, 99999)))
    yield case('repair never mind', REALLY + H(4) + C(2), None, inventory=inv((LARGE_D, 1)))
    yield case('repair then buy', REPAIR + H(3) + C(2), len(REPAIR) + 1, inventory=inv((GIANT_D, 1)))
    # The omni-talisman: tiara (2) or staff (3).
    omni = OPEN + H(3) + C(1)
    for which, other, label in [(2, TIARA, 'tiara'), (3, RC_STAFF, 'staff')]:
        go = omni + H(which) + C(1)
        for male in [True, False]:
            yield case(f'make {label} male {male}', go + C(5), len(go) + 1, male=male,
                       inventory=inv((OMNI, 1), (other, 1)))
        yield case(f'make {label} without', go + C(2), len(go) - 1, inventory=inv((OMNI, 1)))
        yield case(f'make {label} no room', go + C(4), len(go) + 1, inventory=inv((OMNI, 1), (other, 1)),
                   room=0)
    yield case('omni close', omni + [{'op': 'close'}], None, inventory=inv((OMNI, 1)))
    # Options in the client's case, an unregistered option, before registration, the wrong node kind, twice.
    talk = TALK[1]
    yield case('option in the client\'s case', [DEFINE, dict(talk, option='Talk-to')], None)
    yield case('unregistered option', [DEFINE, dict(talk, option='trade')], None)
    yield case('before registration', [talk], None)
    yield case('talk on the player', [DEFINE, dict(talk, node=['player'])], None)
    yield case('registered twice', [DEFINE, DEFINE, talk], None)
