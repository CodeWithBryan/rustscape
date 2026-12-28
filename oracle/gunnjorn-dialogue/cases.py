"""Cases for gunnjorn-dialogue: what the original does, recorded by its generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, attrs, items, ...) plus the kit's
(`inventory`, `freeSlots`, `unstackable`, ...), the quest kit's (`questClasses`, `questStages`) and its `actions`:
`define` (class), `interact` (type, id, option, node) and the dialogue kit's and dialogue-dsl's actions
(oracle/content-kit/ListenerOps.java). `sweep` is the index of an action whose recorded calls each fail once in
turn, or None.
"""

CLASS = 'content.region.fremennik.barbarianoutpost.dialogue.GunnjornDialogue'
QUEST = 'content.region.fremennik.lighthouse.quest.horror.HorrorFromTheDeep'
INDEX = 77  # HorrorFromTheDeep's index
NPC_TYPE = 2  # IntType.NPC ordinal
GUNNJORN = 607
KEY = 3848  # Items.LIGHTHOUSE_KEY_3848

SCOPE = (
    'content/region/fremennik/barbarianoutpost/dialogue/GunnjornDialogue.kt compiled unchanged on JDK 11 with Kotlin '
    '1.8.20 and ConstLib 1.4.28 over the listener kit with the quest kit overlay (oracle/quest-kit/stand-ins, '
    "HorrorFromTheDeep registered through ClassScanner's QUEST branch, the quest's framework sources unchanged) and "
    'the Horror from the Deep stand-ins (oracle/horror-from-the-deep-kit). The cases cover the registration (twice, '
    'and talking before it), both menus (stage 0, stage >= 1 with and without the lighthouse key, stage 100), every '
    'branch of each (the key given with room, refused with a full pack; the agility course, the wall into the '
    'goodbye, rewards, Nothing), closing mid-way and Continues past the end, with failure sweeps. Not packet bytes, '
    'real interfaces or definitions, or a live session.'
)

# Recorded call names the corpus must reach (the generator fails without them).
NEEDED_EVENTS = ['listen.addIds', 'ContentAPI.freeSlots', 'setVarbit']

DEFINE = {'op': 'define', 'class': CLASS}


def talk():
    return [DEFINE, {'op': 'interact', 'type': NPC_TYPE, 'id': GUNNJORN, 'option': 'talk-to', 'node': ['npc', 0]}]


def H(*bs):  # an options menu's first entry is button 2; a Continue is 1
    return [{'op': 'handle', 'b': b} for b in bs]


def C(n=1):
    return H(*[1] * n)


def case(name, actions, sweep=None, stage=1, inventory=None, registered=True, **world):
    out = dict(name=name, actions=actions, npcs=[GUNNJORN])
    out['questClasses'] = [QUEST] if registered else []
    out['questStages'] = {str(INDEX): stage}
    out['inventory'] = {str(k): v for k, v in (inventory or {}).items()}
    out['unstackable'] = [KEY]
    out['varbits'] = {}
    out.update(world)
    return out, sweep


def cases():
    yield case('registration', [DEFINE], 0)
    yield case('registration twice', [DEFINE, DEFINE])
    yield case('talk before registration', [{'op': 'interact', 'type': NPC_TYPE, 'id': GUNNJORN,
                                               'option': 'talk-to', 'node': ['npc', 0]}])
    # The Horror from the Deep menu: stage >= 1 without the key.
    for stage in (1, 2, 5, 100):
        yield case(f'stage {stage} menu', talk(), 1, stage=stage)
    yield case('the key given', talk() + H(2) + C(7), 1)
    yield case('the key given swept', talk() + H(2) + C(7), 7)
    yield case('the key given pages swept', talk() + H(2) + C(4), 6)
    yield case('the key refused, no room', talk() + H(2) + C(7), 7, freeSlots=0)
    yield case('the key given, one slot', talk() + H(2) + C(7), None, freeSlots=1)
    yield case('the key given, full pack by items', talk() + H(2) + C(7), None, inventory={995: 1}, freeSlots=28)
    yield case('horror agility', talk() + H(3) + C(5), 3)
    yield case('horror wall', talk() + H(4) + C(12), 3)
    yield case('horror wall swept', talk() + H(4) + C(12), 13)
    yield case('horror nothing', talk() + H(5) + C(2), 2)
    yield case('horror closed', talk() + H(2) + C(2) + [{'op': 'close'}] + C(2))
    # The standard menu: stage 0, or the key held.
    yield case('stage 0 menu', talk(), 1, stage=0)
    yield case('key held menu', talk(), 1, inventory={KEY: 1})
    yield case('key held stage 100 menu', talk(), None, stage=100, inventory={KEY: 1})
    yield case('stage 0 agility', talk() + H(2) + C(5), 3, stage=0)
    yield case('stage 0 wall', talk() + H(3) + C(12), 3, stage=0)
    yield case('stage 0 rewards', talk() + H(4) + C(3), 3, stage=0)
    yield case('stage 0 nothing', talk() + H(5) + C(2), 2, stage=0)
    yield case('key held rewards', talk() + H(4) + C(3), None, inventory={KEY: 1})
    yield case('unregistered quest', talk() + H(2) + C(3), None, registered=False)
    yield case('stage 0 closed', talk() + H(3) + C(2) + [{'op': 'close'}] + C(1), None, stage=0)
