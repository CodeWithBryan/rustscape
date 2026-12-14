"""Cases for gardener-dialogue-plugin: what the original does, recorded by oracle/gardener-dialogue-plugin/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, attrs, items, male, ...: see
oracle/dialogue-dsl/Harness.java `world`) plus the kit's and its `actions`. Actions: `register` (class), `openId`
(key, npc: an index into npcs), `handle` (c: interface, b: button, the Continue packet), `close`. The plugin does not
override open: DialoguePlugin.open runs handle(0, 0). Topics are buttons 2 and up in their order; a skipPlayer topic
re-runs handle at its stage. The farming world is the case's "patches" (FarmingPatch name -> {"plantable": bool,
"grown": bool}), read by the kit's Patch stand-in; "kdraws" answer Array.random() (the advice).
"""

CLASS = 'content.global.dialogue.GardenerDialoguePlugin'
ELSTAN, LYRA, DANTAERA, KRAGEN = 2323, 2326, 2324, 2325
HESKEL, ELLENA, SELENA = 2340, 2331, 2332
COINS = 995

# Recorded call names the corpus must reach (the generator fails without them).
NEEDED_EVENTS = ['FarmingPatch.getPatchFor', 'Patch.plantable', 'Patch.isGrown', 'Patch.clear',
                 'FarmerPayOptionDialogue', 'FarmerPayOptionDialogue.handle', 'kotlinRandom']

REGISTER = {'op': 'register', 'class': CLASS}
CLOSE = {'op': 'close'}


def talk(key):
    return {'op': 'openId', 'key': key, 'npc': 0}


def H(b=1, c=None):
    """The Continue packet: interp.handle(c, b)."""
    action = {'op': 'handle', 'b': b}
    if c is not None:
        action['c'] = c
    return action


def case(name, npc, actions, sweep=None, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', [npc])
    return out, sweep


def cases():
    allot = [REGISTER, talk(ELSTAN)]
    # The first topics: an allotment's (no tree), a tree patch grown (the chop topic), planted but not grown, empty
    # (plantable null: isGrown never read), a fruit tree and hops gardener.
    yield case('greeting allotment', ELSTAN, allot, 1)
    tree = dict(patches={'N_FALADOR_TREE': {'plantable': True, 'grown': True}})
    yield case('greeting tree grown', HESKEL, [REGISTER, talk(HESKEL)], 1, **tree)
    yield case('greeting tree growing', HESKEL, [REGISTER, talk(HESKEL)], 1,
               patches={'N_FALADOR_TREE': {'plantable': True, 'grown': False}})
    yield case('greeting tree empty', HESKEL, [REGISTER, talk(HESKEL)], 1,
               patches={'N_FALADOR_TREE': {'plantable': False, 'grown': True}})
    yield case('greeting fruit tree', ELLENA, [REGISTER, talk(ELLENA)], 1,
               patches={'CATHERBY_FRUIT_TREE': {'plantable': True, 'grown': True}})
    yield case('greeting hops', SELENA, [REGISTER, talk(SELENA)], 1)
    yield case('topics again', ELSTAN, allot + [H(1)], 2)
    yield case('topic out of range', ELSTAN, allot + [H(6)], 2)

    # Look after my crops: a two-patch gardener asks which (each of the four names its two), then the pay dialogue
    # for that patch opens (getPatchFor, FarmerPayOptionDialogue without quick pay); the file's first Continue.
    for npc in (ELSTAN, LYRA, DANTAERA, KRAGEN):
        crops = [REGISTER, talk(npc), H(2), H(1), H(1)]
        yield case(f'{npc} crops line', npc, crops[:3], 2)
        yield case(f'{npc} which', npc, crops[:4], 3)
        yield case(f'{npc} which topics', npc, crops, 4)
        for b in (2, 3):
            yield case(f'{npc} crops patch {b}', npc, crops + [H(b), H(1)], 6)
            yield case(f'{npc} crops patch {b} continue', npc, crops + [H(b), H(1), H(1)], 7)
    one = [REGISTER, talk(SELENA), H(2), H(1)]
    yield case('one patch crops', SELENA, one, 3)
    yield case('one patch crops continue', SELENA, one + [H(1)], 4)
    yield case('tree gardener not grown crops', HESKEL, [REGISTER, talk(HESKEL), H(2), H(1)], 3,
               patches={'N_FALADOR_TREE': {'plantable': True, 'grown': False}})

    # Chop my tree down: declined, or the 200 coins asked; paid (the removal answered by the case's bank "remove" flag, then
    # the patch cleared), refused, without the coins, the removal failing.
    chop = [REGISTER, talk(HESKEL), H(2), H(1), H(1)]
    yield case('chop why', HESKEL, chop[:4], 3, **tree)
    yield case('chop topics', HESKEL, chop, 4, **tree)
    yield case('chop myself', HESKEL, chop + [H(2), H(1)], 6, **tree)
    pay = chop + [H(3), H(1), H(1)]
    coins = dict(inventory={str(COINS): 500}, stackable=[COINS], bank={'remove': True}, **tree)
    yield case('chop price', HESKEL, pay[:7], 6, **coins)
    yield case('chop pay topics', HESKEL, pay, 7, **coins)
    yield case('chop paid', HESKEL, pay + [H(2), H(1)], 9, **coins)
    yield case('chop paid continue', HESKEL, pay + [H(2), H(1), H(1)], None, **coins)
    yield case('chop removal fails', HESKEL, pay + [H(2), H(1)], 9,
               inventory={str(COINS): 200}, stackable=[COINS], **tree)
    yield case('chop too dear', HESKEL, pay + [H(3), H(1)], 9, **coins)
    yield case('chop no coins', HESKEL, pay, 7, inventory={str(COINS): 199}, stackable=[COINS], **tree)
    yield case('chop no coins end', HESKEL, pay + [H(1)], 8, inventory={str(COINS): 199}, stackable=[COINS], **tree)
    # A fruit tree gardener: the chop topic is for TREE_PATCH only.
    yield case('chop fruit tree gardener', ELLENA, [REGISTER, talk(ELLENA), H(2), H(1)], 3,
               patches={'CATHERBY_FRUIT_TREE': {'plantable': True, 'grown': True}})

    # Farming advice: each of the 18 lines (one draw of the array), for a male and a female player (two lines name
    # the craftsman or craftswoman; the array is built whole on every visit), then back to the first topics.
    advice = allot + [H(3), H(1)]
    for i in range(18):
        for male in (True, False):
            sweep = 3 if i in (0, 8) else None
            yield case(f'advice {i} male {male}', ELSTAN, advice, sweep, kdraws=[i], male=male)
    yield case('advice then topics', ELSTAN, advice + [H(1)], 4, kdraws=[3])
    yield case('advice twice', ELSTAN, advice + [H(1), H(3), H(1)], 6, kdraws=[5, 16])

    # The items for sale: page one (plant cure, compost, rake) and page two (watering can, trowel, dibber); each
    # bought (the removal answered by the case's bank "remove" flag), the removal failing (the message), declined.
    sell = allot + [H(4), H(1), H(1)]
    yield case('sell line', ELSTAN, allot + [H(4)], 2)
    yield case('sell npc line', ELSTAN, allot + [H(4), H(1)], 3)
    yield case('sell page one', ELSTAN, sell, 4)
    yield case('sell page two', ELSTAN, sell + [H(5)], 5)
    yield case('sell back to page one', ELSTAN, sell + [H(5), H(5)], 6)
    yield case('forget it', ELSTAN, sell + [H(5), H(6)], 6)
    yield case('forget it end', ELSTAN, sell + [H(5), H(6), H(1)], 7)
    items = [('cure', [H(2)], 25, 6036), ('compost', [H(3)], 35, 6032), ('rake', [H(4)], 15, 5341),
             ('can', [H(5), H(2)], 25, 5340), ('trowel', [H(5), H(3)], 15, 5325), ('dibber', [H(5), H(4)], 15, 5343)]
    for name, pick, price, item in items:
        offer = sell + pick + [H(1), H(1)]
        n = len(offer)
        rich = dict(inventory={str(COINS): 100}, stackable=[COINS, item], bank={'remove': True})
        yield case(f'{name} offer', ELSTAN, offer[:-1], n - 2, **rich)
        yield case(f'{name} options', ELSTAN, offer, n - 1, **rich)
        yield case(f'{name} bought', ELSTAN, offer + [H(2)], n, **rich)
        yield case(f'{name} bought end', ELSTAN, offer + [H(2), H(1)], None, **rich)
        yield case(f'{name} too few', ELSTAN, offer + [H(2)], n,
                   inventory={str(COINS): price - 1}, stackable=[COINS, item])
        yield case(f'{name} declined', ELSTAN, offer + [H(3)], n, **rich)
        yield case(f'{name} declined end', ELSTAN, offer + [H(3), H(1)], None, **rich)

    # That's all, thanks.
    yield case("that's all", ELSTAN, allot + [H(5)], 2)
    yield case("that's all end", ELSTAN, allot + [H(5), H(1)], None)

    # Lifecycle: an NPC that is not a gardener (Farmers.forId answers null), not registered, opened without an NPC,
    # closed mid-way then continued.
    yield case('not a gardener', 1, [REGISTER, talk(ELSTAN)], 1)
    yield case('not registered', ELSTAN, [talk(ELSTAN)], 0)
    yield case('registered only', ELSTAN, [REGISTER], 0)
    yield case('opened without npc', ELSTAN, [REGISTER, {'op': 'openId', 'key': ELSTAN}], 1)
    yield case('closed then continue', ELSTAN, allot + [CLOSE, H(2)], None)
    yield case('closed in the sale', ELSTAN, sell + [CLOSE, H(2)], None)
