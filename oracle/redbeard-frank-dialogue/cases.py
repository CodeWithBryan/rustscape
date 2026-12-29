"""Cases for redbeard-frank-dialogue: what the original RedbeardFrankDialogue and PiratesTreasurePlugin do, recorded by
oracle/redbeard-frank-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, inventory, bankItems, freeSlots, attrs) plus the
quest kit's `questClasses` (PiratesTreasure, registered through ClassScanner's QUEST branch) and `questStages`, and
this overlay's diary flags (diaryCanReplace, diaryHasClaimed, diaryHasCompleted, diaryFlag, diaryGrant) and
`gardenerAttack`. Actions: `register` (the dialogue), `openId` (Talk-to), `openArgs` (a null NPC), `handle`
(Continue; an option is its button), `registerOption` (PiratesTreasurePlugin.newInstance), `sceneryOption`,
`itemOption` and `dig` (the action DigSpadeHandler holds at a location, run).
`sweep` is the index of an action whose recorded calls each fail once in turn, or None.
"""

CLASS = 'content.region.asgarnia.portsarim.dialogue.RedbeardFrankDialogue'
QUEST = 'content.region.asgarnia.portsarim.quest.piratestreasure.PiratesTreasure'
PLUGIN = 'content.region.asgarnia.portsarim.quest.piratestreasure.PiratesTreasurePlugin'
NPC = 375
INDEX = 23            # PiratesTreasure's index
RUM, KEY, NOTE, CASKET = 431, 432, 433, 7956

NEEDED_EVENTS = ['setVarp', 'diaryCanReplace', 'diaryHasClaimed', 'diaryHasCompleted', 'diaryFlagRewarded',
                 'diaryGrantReplacement', 'groundCreatePlayer', 'sceneryHandlerPut', 'handlerPut', 'digRegister',
                 'npcCreate', 'npcSetAttribute', 'npcSetRespawn', 'npcInit', 'combatAttack', 'hintIcon',
                 'gardenerAttack', 'openComponent']

REGISTER = {'op': 'register', 'class': CLASS}
OPTION = {'op': 'registerOption', 'class': PLUGIN}
TALK = {'op': 'openId', 'key': NPC, 'npc': 0}
CHEST = {'op': 'sceneryOption', 'id': 2079, 'option': 'open', 'at': [3219, 3395, 1]}
READ = {'op': 'itemOption', 'id': NOTE, 'option': 'read'}
OPEN = {'op': 'itemOption', 'id': CASKET, 'option': 'open'}
DIG = {'op': 'dig', 'at': [2999, 3383, 0]}
DIG2 = {'op': 'dig', 'at': [3000, 3383, 0]}


def H(b=1):
    return {'op': 'handle', 'b': b}


def O(n):
    """Option n of an options interface: its button n + 1 (the interpreter passes buttonId - 1)."""
    return H(n + 1)


def C(n):
    """n Continues."""
    return [H(1)] * n


def case(name, actions, sweep=None, stage=0, registered=True, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', [NPC])
    out.setdefault('unstackable', [RUM, KEY, NOTE, CASKET, 1635, 1605])
    out.setdefault('stackable', [995])
    out['questClasses'] = [QUEST] if registered else []
    out['questStages'] = {str(INDEX): stage}
    return out, sweep


def steps(name, actions, stage=0, extra=1, **world):
    """`name: k` for each prefix of `actions` past the open, each swept at its last action, then Continues past."""
    for i in range(2, len(actions) + 1):
        yield case(f'{name}: {i}', actions[:i], i - 1, stage=stage, **world)
    for k in range(1, extra + 1):
        yield case(f'{name}: past the end {k}', actions + C(k), None, stage=stage, **world)


def cases():
    start = [REGISTER, TALK]
    # Stage 0: the greeting and the four options.
    menu0 = start + C(1)
    yield from steps('stage 0: treasure accepted', menu0 + [O(1)] + C(4) + [O(1)] + C(5))
    yield from steps('stage 0: treasure declined', menu0 + [O(1)] + C(4) + [O(2)] + C(2))
    yield from steps('stage 0: arr', menu0 + [O(2)] + C(2), extra=0)
    yield from steps('stage 0: trade', menu0 + [O(3)] + C(2))
    yield from steps('stage 0: diary first time', menu0 + [O(4)] + C(1), attrs={'falador-diary-talk-first-time': True})
    yield case('stage 0: an unknown button', menu0 + [H(9)], len(menu0))
    yield case('stage 0: an unknown button, Continue', menu0 + [H(9), H()], None)
    # Stage 10: the rum.
    for held, path in [(False, C(6)), (True, C(6))]:
        inv = {str(RUM): 1} if held else {}
        yield from steps(f'stage 10, rum {held}', start + path, stage=10, inventory=inv)
    yield case('stage 10, rum, full pack', start + C(6), 5, stage=10, inventory={str(RUM): 1}, freeSlots=0)
    yield case('stage 10, rum, full pack: on', start + C(9), None, stage=10, inventory={str(RUM): 1}, freeSlots=0)
    # Stage 20: the key held, banked or lost.
    yield case('stage 20, key held', start + C(1), 1, stage=20, inventory={str(KEY): 1})
    yield case('stage 20, key held: arr', start + C(1) + [O(1)] + C(2), None, stage=20, inventory={str(KEY): 1})
    yield case('stage 20, key banked', start + C(1), 1, stage=20, bankItems={str(KEY): 1})
    yield from steps('stage 20, key lost', start + C(4), stage=20)
    yield case('stage 20, key lost, full pack', start + C(4), 3, stage=20, freeSlots=0)
    # Other stages: the three options.
    for stage in (1, 15, 100):
        yield case(f'stage {stage}: options', start + C(1), 1, stage=stage)
        yield from steps(f'stage {stage}: trade', start + C(1) + [O(2)] + C(2), stage=stage)
        yield case(f'stage {stage}: unknown button', start + C(1) + [H(7)], 2, stage=stage)
    # The diary.
    diary = start + C(1) + [O(3)]
    yield from steps('diary: first time', diary + C(5) + [O(4)] + C(1), stage=100,
                     attrs={'falador-diary-talk-first-time': True})
    menu = diary + C(2)
    yield case('diary: menu', menu, len(menu) - 1, stage=100)
    for flags in [{}, {'diaryHasClaimed': True}, {'diaryHasCompleted': True}, {'diaryCanReplace': True},
                  {'diaryHasCompleted': True, 'diaryFlag': True}]:
        label = ','.join(sorted(flags)) or 'none'
        yield from steps(f'diary reward [{label}]', menu + [O(1)] + C(10), stage=100, **flags)
    yield from steps('diary: replaced', menu + [O(1)] + C(3), stage=100, diaryCanReplace=True, diaryGrant=True)
    yield from steps('diary: doing good', menu + [O(2)] + C(2), stage=100)
    for claimed in (False, True):
        ask = menu + [O(3)] + C(1)
        flags = {'diaryHasClaimed': True} if claimed else {}
        n = 5 if claimed else 4
        for k in range(1, n + 1):
            yield from steps(f'diary question {k}, claimed {claimed}', ask + [O(k)] + C(4), stage=100, extra=0,
                             **flags)
        yield case(f'diary question unknown, claimed {claimed}', ask + [H(9)], len(ask), stage=100, **flags)
    yield case('diary: an unknown button', menu + [H(9)], len(menu), stage=100)
    yield case('unregistered', start, 1, registered=False)
    yield case('unregistered: Continue', start + C(1), 2, registered=False)
    yield case('null npc', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': [None]}], 1)
    yield case('null npc: Continue', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': [None]}, H()], None)

    # PiratesTreasurePlugin.
    yield case('plugin: registration', [OPTION], 0)
    yield case('plugin: chest', [OPTION, CHEST], 1)
    yield case('plugin: chest search', [OPTION, dict(CHEST, option='search')], None)
    yield case('plugin: read', [OPTION, READ], 1)
    yield case('plugin: read, then the journal', [OPTION, READ, TALK], None, stage=20)
    yield case('plugin: casket', [OPTION, OPEN], 1, inventory={str(CASKET): 1})
    yield case('plugin: casket, full', [OPTION, OPEN], 1, inventory={str(CASKET): 1}, freeSlots=0)
    yield case('plugin: casket not held', [OPTION, OPEN], 1)
    yield case('plugin: an item option not put', [OPTION, dict(READ, option='drop')], None)
    for stage in (0, 10, 19, 21, 100):
        yield case(f'plugin: dig at {stage}', [OPTION, DIG], 1, stage=stage)
    yield case('plugin: dig at 20, the gardener', [OPTION, DIG], 1, stage=20)
    yield case('plugin: dig at 20, the gardener (second spot)', [OPTION, DIG2], 1, stage=20)
    yield case('plugin: dig at 20 twice', [OPTION, DIG, DIG], 2, stage=20)
    yield case('plugin: dig at 20, already dug', [OPTION, DIG], 1, stage=20, attrs={'gardener-dug': True})
    yield case('plugin: dig at 20, attacked: the finish', [OPTION, DIG], 1, stage=20, gardenerAttack=True, questRandom=[0])
    yield case('plugin: dig at 20, attacked, full', [OPTION, DIG], 1, stage=20, gardenerAttack=True, freeSlots=0, questRandom=[0])
    yield case('plugin: dig elsewhere', [OPTION, {'op': 'dig', 'at': [2998, 3383, 0]}], None, stage=20)
    yield case('plugin: dig, unregistered quest', [OPTION, DIG], 1, stage=20, registered=False)
    yield case('plugin: the dig, then Frank', [REGISTER, OPTION, DIG, TALK], 3, stage=20, gardenerAttack=True, questRandom=[0])
