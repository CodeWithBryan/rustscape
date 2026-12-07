"""Cases for aubury-dialogue-plugin: what the original WizardTowerPlugin.AuburyDialoguePlugin does, recorded by
oracle/aubury-dialogue-plugin/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, inventory, bankItems, room, the flags
`master` (Skillcape.isMaster) and `skillcape` (Skillcape.purchase) in `bank`, `shop`) plus the quest kit's
`questClasses` (RuneMysteries) and `questStages`. Actions: `register` (Aubury's dialogue, the nested class),
`openId` (Talk-to), `handle` (Continue; an option is its button, `c` the interface the after-quest options check).
"""

CLASS = 'content.region.misthalin.wiztower.handlers.WizardTowerPlugin$AuburyDialoguePlugin'
QUEST = 'content.region.misthalin.lumbridge.quest.runemysteries.RuneMysteries'
NPC = 553
INDEX = 27            # RuneMysteries' index
PACKAGE, NOTES = 290, 291

NEEDED_EVENTS = ['add', 'remove', 'containsItem', 'groundCreate', 'location', 'openShop',
                 'skillcapeMaster', 'skillcapePurchase', 'essenceTeleport']

REGISTER = {'op': 'register', 'class': CLASS}
TALK = {'op': 'openId', 'key': NPC, 'npc': 0}


def H(b, c=None):
    action = {'op': 'handle', 'b': b}
    if c is not None:
        action['c'] = c
    return action


def O(n, c=None):
    """Option n of an options interface: its button n + 1 (the first line is the title)."""
    return H(n + 1, c)


def C(n):
    """n Continues."""
    return [H(1)] * n


def case(name, actions, sweep=None, stage=0, master=False, cape=None, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', [NPC])
    out.setdefault('unstackable', [PACKAGE, NOTES])
    flags = {'master': master}
    if cape is not None:
        flags['skillcape'] = cape
    out['bank'] = flags
    out['questClasses'] = [QUEST]
    out['questStages'] = {str(INDEX): stage}
    return out, sweep


def cases():
    start = [REGISTER, TALK]
    # Not started: the runes offer, the shop or not.
    yield case('greeting', start, 1)
    menu = start + [H(1)]
    yield case('not started: options', menu, 2)
    yield case('not started: the shop', menu + [O(1)], 3)
    yield case('not started: the shop refused', menu + [O(1)], 3, shop=False)
    yield case('not started: no thank you', menu + [O(2), H(1)], 3)
    yield case('stage 10: options', menu + [O(2), H(1)], None, stage=10)
    # A master of Runecrafting: the skillcape.
    yield case('master: options', start, 1, master=True)
    cape = start + [O(1), H(1), H(1)]                # "Can I buy ...", the price, the options
    yield case('master: the price', cape, 3, master=True)
    yield case('master: bought', cape + [O(1), H(1), H(1)], len(cape) + 1, master=True, cape=True)
    yield case('master: not bought', cape + [O(1), H(1), H(1)], len(cape) + 1, master=True, cape=False)
    yield case('master: no', cape + [O(2)], len(cape), master=True)
    yield case('master: something else', start + [O(2), H(1), O(1)], 2, master=True)
    # Stage 30: the package for Aubury (stage 40).
    s30 = menu
    yield case('stage 30: options', s30, 2, stage=30)
    yield case('stage 30: the shop', s30 + [O(1)], 3, stage=30)
    yield case('stage 30: no thank you', s30 + [O(2), H(1)], 3, stage=30)
    deliver = s30 + [O(3)] + C(2)                    # the player's line twice, Aubury's answer
    yield case('stage 30: no package', deliver + C(4), len(deliver), stage=30)
    package = {str(PACKAGE): 1}
    yield case('stage 30: the package handed', deliver + C(3), len(deliver) + 1, stage=30, inventory=package)
    yield case('stage 30: handed, talk again', deliver + C(3) + [TALK, H(1), H(1), H(1)], None, stage=30,
               inventory=package)
    # Stage 40: the notes (stage 50), from open.
    yield case('stage 40: thanks', start, 1, stage=40)
    notes = start + C(3)
    yield case('stage 40: the notes', notes + [H(1)], len(notes) - 1, stage=40)
    yield case('stage 40: the notes dropped', notes, len(notes) - 1, stage=40, room=0)
    yield case('stage 40: the notes on a master', notes, None, stage=40, master=True)
    # Stage 50: the reminder; the notes again when lost.
    s50 = start + C(2)
    yield case('stage 50: the reminder (notes held)', s50 + C(2) + [O(2), H(1)], 3, stage=50,
               inventory={str(NOTES): 1})
    yield case('stage 50: notes banked, the shop', s50 + C(2) + [O(1)], 3, stage=50, bankItems={str(NOTES): 1})
    yield case('stage 50: the notes lost, duplicates', s50 + C(3), 3, stage=50)
    yield case('stage 50: duplicates dropped', s50 + C(3), len(s50) + 2, stage=50, room=0)
    # After the quest: the options (interface 230), the shop, the essence teleport.
    after = start + [H(1)]
    yield case('complete: options', after, 2, stage=100)
    yield case('complete: the shop', after + [O(1, 230)], 3, stage=100)
    yield case('complete: no thanks', after + [O(2, 230), H(1)], 3, stage=100)
    yield case('complete: the essence teleport', after + [O(3, 230), H(1)], 4, stage=100)
    yield case('complete: another interface', after + [O(3, 228), H(1)], 3, stage=100)
    yield case('close mid-way', start + [{'op': 'close'}], 2, stage=30)
