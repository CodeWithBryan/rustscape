"""Cases for jossik-dialogue: what the original does, recorded by its generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, attrs, items, ...) plus the kit's
(`inventory`, `bankItems`, `equipment`, `freeSlots`, `unstackable`, `npcShops`, `remove`), the quest kit's (`questClasses`,
`questStages`), the Horror from the Deep kit's (`godBook`, `godBooks`) and its `actions`: `define` (class),
`interact` (type, id, option, node) and the dialogue kit's and dialogue-dsl's actions
(oracle/content-kit/ListenerOps.java). `sweep` is the index of an action whose recorded calls each fail once in
turn, or None.
"""

CLASS = 'content.region.fremennik.lighthouse.dialogue.JossikDialogue'
QUEST = 'content.region.fremennik.lighthouse.quest.horror.HorrorFromTheDeep'
INDEX = 77  # HorrorFromTheDeep's index
NPC_TYPE = 2  # IntType.NPC ordinal
JOSSIK = 1334
CASKET, COINS = 3849, 995
NEEDS = '/save:needs-casket'  # HFTD_NEEDS_CASKET
BOOKS = [3840, 3844, 3842]  # GodBook's completed books, by ordinal
DAMAGED = [3839, 3843, 3841]  # and damaged

SCOPE = (
    'content/region/fremennik/lighthouse/dialogue/JossikDialogue.kt and content/data/GodBook.java compiled unchanged '
    'on JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28 over the listener kit with the quest kit overlay '
    "(oracle/quest-kit/stand-ins, HorrorFromTheDeep registered through ClassScanner's QUEST branch, the quest's "
    'framework sources unchanged) and the Horror from the Deep stand-ins (oracle/horror-from-the-deep-kit: '
    "GlobalData's godBook and hasCompletedGodBook from the case, compile-only members GodBook's page methods "
    'name). The cases cover the registration (twice, and talking before it), the shop (with and without one), the '
    'prayerbooks with each completed or damaged book lost or kept (inventory, bank, equipment), none left to sell, '
    'a damaged book held, the sale of each uncompleted book (the menu without completed ones; no coins, no room, '
    'bought, cancelled), the casket held or owed (each god, the second-look menu down every path, both at once), '
    'closing mid-way and Continues past the end, with failure sweeps. Item names are the kit\'s ("Item <id>"), not '
    'the cache\'s; not packet bytes, real interfaces or a live session.'
)

# Recorded call names the corpus must reach (the generator fails without them).
NEEDED_EVENTS = ['listen.addIds', 'ContentAPI.openNpcShop', 'ContentAPI.hasAnItem', 'godBook', 'setGodBook',
                 'hasCompletedGodBook', 'ContentAPI.setAttribute']

DEFINE = {'op': 'define', 'class': CLASS}


def talk():
    return [DEFINE, {'op': 'interact', 'type': NPC_TYPE, 'id': JOSSIK, 'option': 'talk-to', 'node': ['npc', 0]}]


def H(*bs):  # an options menu's first entry is button 2; a Continue is 1
    return [{'op': 'handle', 'b': b} for b in bs]


def C(n=1):
    return H(*[1] * n)


def case(name, actions, sweep=None, inventory=None, attrs=None, completed=(), god_book=None, **world):
    out = dict(name=name, actions=actions, npcs=[JOSSIK])
    out['questClasses'] = [QUEST]
    out['questStages'] = {str(INDEX): 100}
    out['inventory'] = {str(k): v for k, v in (inventory or {}).items()}
    out['attrs'] = dict(attrs or {})
    out['unstackable'] = [CASKET] + BOOKS + DAMAGED
    out['stackable'] = [COINS]
    out['godBooks'] = list(completed)
    if god_book is not None:
        out['godBook'] = god_book
    out.setdefault('npcShops', [JOSSIK])
    out.setdefault('remove', True)  # removeItem(player, Item)'s answer (the kit's flag)
    out.update(world)
    return out, sweep


PRAYER = talk() + C(1) + H(3)  # "Hello again", then "Have you found any prayerbooks?" (its spoken line follows)
SHOP = talk() + C(1) + H(2)


def cases():
    yield case('registration', [DEFINE], 0)
    yield case('registration twice', [DEFINE, DEFINE])
    yield case('talk before registration', [{'op': 'interact', 'type': NPC_TYPE, 'id': JOSSIK, 'option': 'talk-to',
                                               'node': ['npc', 0]}])
    yield case('standard menu', talk() + C(1), 1)
    yield case('shop', SHOP + C(3), 3)
    yield case('shop swept', SHOP + C(3), 4)
    yield case('no shop', SHOP + C(3), None, npcShops=[])
    # Prayerbooks: nothing completed, nothing held: the sale.
    yield case('prayerbooks sale', PRAYER + C(3), 3)
    yield case('prayerbooks sale swept', PRAYER + C(3), 4)
    # Every book completed and kept: none.
    yield case('all completed, all held', PRAYER + C(3), 4, inventory={b: 1 for b in BOOKS}, completed=[0, 1, 2])
    for o in range(3):
        yield case(f'completed {o} lost', PRAYER + C(3), 4, completed=[o])
        yield case(f'completed {o} in the bank', PRAYER + C(3), None, completed=[o], bankItems={str(BOOKS[o]): 1})
        yield case(f'completed {o} worn', PRAYER + C(3), None, completed=[o], equipment={str(BOOKS[o]): 1})
        yield case(f'damaged {o} lost', PRAYER + C(3), 4, god_book=o)
        yield case(f'damaged {o} held', PRAYER + C(3), None, god_book=o, inventory={DAMAGED[o]: 1})
        yield case(f'damaged {o} held, not filling', PRAYER + C(3), None, inventory={DAMAGED[o]: 1})
    yield case('two completed lost and a damaged one', PRAYER + C(3), 4, completed=[0, 2], god_book=1)
    yield case('god book out of range', PRAYER + C(3), 4, god_book=5)
    # The sale's menu (after its three-line page): the books not completed, then "Don't buy anything."
    MENU = PRAYER + C(2)
    yield case('sale menu, all three', MENU, 4)
    yield case('sale menu, one completed', MENU + C(1), None, completed=[1], inventory={BOOKS[1]: 1})
    yield case('sale menu, two completed', MENU + C(1), None, completed=[0, 2], inventory={BOOKS[0]: 1, BOOKS[2]: 1})
    for o in range(3):
        yield case(f'buy {o}', MENU + H(2 + o) + C(2), 1 + len(MENU), inventory={COINS: 5000})
        yield case(f'buy {o} swept', MENU + H(2 + o) + C(2), len(MENU) - 1, inventory={COINS: 6000})
    yield case('buy no coins', MENU + H(2) + C(2), len(MENU), inventory={COINS: 4999})
    yield case('buy no room', MENU + H(3) + C(2), len(MENU), inventory={COINS: 5000}, freeSlots=0)
    yield case('buy, the coins not removed', MENU + H(2) + C(2), len(MENU), inventory={COINS: 5000}, remove=False)
    yield case('buy cancelled', MENU + H(5) + C(2), len(MENU))
    yield case('buy with one completed', MENU + H(3) + C(2), None, completed=[0], inventory={COINS: 5000, BOOKS[0]: 1})
    # The casket: held or owed.
    for held, attrs, inv in [('held', {}, {CASKET: 1}), ('owed', {NEEDS: True}, {}), ('both', {NEEDS: True}, {CASKET: 1})]:
        steps = 4 if held != 'owed' else 3
        start = talk() + C(3 + steps)
        yield case(f'casket {held} start', start, 1, inventory=inv, attrs=attrs)
        for o, god in enumerate(['sara', 'zammy', 'guthix']):
            yield case(f'casket {held} {god} confirmed', start + H(2 + o) + C(2) + H(2 + o) + C(4),
                       len(start) + 5 if held == 'held' else None, inventory=inv, attrs=attrs)
        yield case(f'casket {held} second look', start + H(2) + C(2) + H(3) + C(2) + H(4) + C(2) + H(4) + C(4),
                   None, inventory=inv, attrs=attrs)
    yield case('casket held swept', talk() + C(7), 2, inventory={CASKET: 1})
    yield case('casket owed false', talk() + C(1), None, attrs={NEEDS: False})
    yield case('casket closed', talk() + C(2) + [{'op': 'close'}] + C(2), None, inventory={CASKET: 1})
    yield case('casket book no room', talk() + C(7) + H(2) + C(2) + H(2) + C(4), None, inventory={CASKET: 1},
               freeSlots=0)
