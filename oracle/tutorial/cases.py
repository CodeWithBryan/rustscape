"""Cases for the tutorial oracle: what the original Tutorial Island start does (TutorialLoginCheck, TutorialStage.load
with hideTabs, the progress bar and the hint icons, sendStageDialog and TutorialDialogPreserver, CharacterDesign,
SkippyNPC.tick, SkipTutorialDialogue and TutorialMagicTutorDialogue), recorded by oracle/tutorial/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (`npcs`, `attrs`, `inventory`, `male`, `draws`,
`settings`, `serverName`) plus this oracle's: `totalLevel` (Skills.getTotalLevel, 33 when absent), `itemCounts`
(Container.itemCount by container), `hintSlots` (the slots HintIconManager.registerHintIcon answers, in order),
`freeSlot`, `spellBook`, `looks` and `colors` (the appearance cache by part), `artificial`, `defaultClan`, `xpRates`,
`ironmanOption` and `rules` (ServerConstants). Actions: the kit's `register`, `openId`, `handle` and `close`, the
listener kit's `define` and `interact`, and this oracle's `login` (TutorialLoginCheck.login), `pulses` (the kept
pulses and run tasks, the least delay first), `stage` (`stage`, `login`: TutorialStage.load), `design`
(CharacterDesign.open), `designButton` (`b`: CharacterDesign.handleButtons), `skippyTick` (SkippyNPC.tick) and
`preserve` (TutorialDialogPreserver.process).
"""

SKIP_CLASS = 'content.region.misc.tutisland.dialogue.SkipTutorialDialogue'
MAGIC_CLASS = 'content.region.misc.tutisland.dialogue.TutorialMagicTutorDialogue'
NPC = 2  # IntType.NPC.ordinal
SKIPPY, TERROVA = 2796, 946
AIR, MIND, RAW_SHRIMPS = 556, 558, 317

# Every NPC TutorialStage finds for a hint icon.
HINT_NPCS = [945, 943, 952, 942, 949, 948, 944, 86, 947, 954, 946, 41]

NEEDED_EVENTS = ['ContentAPI.getAttribute', 'ContentAPI.setAttribute', 'totalLevel', 'itemCount', 'submitPulse',
                 'runPulse', 'runTaskBody', 'hook', 'unhook', 'openOverlay', 'interfaceText', 'findNPC',
                 'registerHintIcon', 'removeHintIcon', 'freeSlot', 'teleport', 'lock', 'openTab', 'removeTabs',
                 'restoreTabs', 'setViewedTab', 'openComponent', 'closeInterface', 'changeGender', 'changeLook',
                 'changeColor', 'appearanceSync', 'sendChat', 'clear', 'addAll', 'closeOverlay', 'currentClan',
                 'publish', 'listen.add']

LOGIN = {'op': 'login'}
PULSES = {'op': 'pulses'}
C = {'op': 'handle', 'b': 1}


def O(k):
    """Option k of an options interface."""
    return {'op': 'handle', 'b': k + 1}


def stage(n, login=False):
    return {'op': 'stage', 'stage': n, 'login': login}


def button(b):
    return {'op': 'designButton', 'b': b}


def talk(npc, index=0):
    return {'op': 'interact', 'type': NPC, 'id': npc, 'option': 'talk-to', 'node': ['npc', index]}


def case(name, actions, sweep=None, **world):
    out = dict(name=name, actions=actions)
    out.setdefault('npcs', list(HINT_NPCS))
    out['stackable'] = [AIR, MIND, RAW_SHRIMPS]
    out.update(world)
    return out, sweep


def cases():
    # TutorialLoginCheck.
    yield case('login: new account', [LOGIN, PULSES], 1)
    yield case('login: new account, login', [LOGIN], 0)
    yield case('login: complete', [LOGIN], 0, attrs={'tutorial:complete': True})
    yield case('login: total level 34', [LOGIN], 0, totalLevel=34)
    yield case('login: total level 33', [LOGIN], None, totalLevel=33)
    yield case('login: banked items', [LOGIN], 0, itemCounts={'bank': 1})
    yield case('login: carried items', [LOGIN], 0, itemCounts={'inventory': 2})
    yield case('login: stage 5 with items', [LOGIN, PULSES], 1, attrs={'tutorial:stage': 5},
               itemCounts={'inventory': 3}, totalLevel=40, hintSlots=[2])
    yield case('login: stage 71', [LOGIN, PULSES], None, attrs={'tutorial:stage': 71}, hintSlots=[1])
    # TutorialStage.load at every stage, at login and not.
    for n in range(72):
        attrs = {'tutorial:stage': n}
        yield case(f'stage {n} at login', [stage(n, True)], 0, attrs=attrs, hintSlots=[3], freeSlot=1)
        yield case(f'stage {n}', [stage(n)], None, attrs=dict(attrs, **{'tutorial:hinticon': 2}),
                   hintSlots=[4], freeSlot=2)
    yield case('stage 0 then its task', [stage(0, True), PULSES], 1, attrs={'tutorial:stage': 0})
    yield case('stage 32 then its pulse', [stage(32), PULSES], 1, attrs={'tutorial:stage': 32}, hintSlots=[1, 5])
    yield case('stage 45 then its task', [stage(45, True), PULSES], 1, attrs={'tutorial:stage': 45})
    yield case('stage 49 with the weapon interface', [stage(47), stage(49)], 1, attrs={'tutorial:stage': 49})
    yield case('stage 14 with raw shrimps', [stage(14)], 0, attrs={'tutorial:stage': 14},
               inventory={str(RAW_SHRIMPS): 1})
    yield case('stage 2 without the guide', [stage(2)], 0, attrs={'tutorial:stage': 2}, npcs=[])
    yield case('stage 7, female', [stage(7)], None, attrs={'tutorial:stage': 7}, male=False)
    yield case('stage 16, another server', [stage(16)], None, attrs={'tutorial:stage': 16}, serverName='Rustscape')
    yield case('stage 0, no settings', [stage(0)], 0, attrs={'tutorial:stage': 0}, settings=None)
    yield case('stage 5, stage attribute 70', [stage(5)], None, attrs={'tutorial:stage': 70})
    yield case('stage 72', [stage(72)], 0, attrs={'tutorial:stage': 72})
    yield case('stage 3, hint slot 8', [stage(3)], None, attrs={'tutorial:stage': 3, 'tutorial:hinticon': 8})
    yield case('stage 3, hint slot -1', [stage(3)], None, attrs={'tutorial:stage': 3, 'tutorial:hinticon': -1})
    yield case('stage 3, hint slot 0', [stage(3)], None, attrs={'tutorial:stage': 3, 'tutorial:hinticon': 0})
    yield case('stage 18 at 50%', [stage(18)], None, attrs={'tutorial:stage': 36})
    # TutorialDialogPreserver.
    yield case('preserve stage 0', [{'op': 'preserve'}], 0, attrs={'tutorial:stage': 0})
    yield case('preserve stage 39', [{'op': 'preserve'}], 0, attrs={'tutorial:stage': 39})
    yield case('preserve stage 71', [{'op': 'preserve'}], None, attrs={'tutorial:stage': 71})
    yield case('preserve stage 99', [{'op': 'preserve'}], 0, attrs={'tutorial:stage': 99})
    # CharacterDesign.
    yield case('design', [{'op': 'design'}], 0)
    yield case('design, female', [{'op': 'design'}], None, male=False)
    yield case('design, confirm', [{'op': 'design'}, button(362)], 1, looks={'0': 5, '2': 19}, colors={'4': 3})
    looks = [92, 93, 92, 93, 97, 98, 98, 341, 342, 345, 346, 349, 350, 353, 354, 357, 358]
    yield case('design, every look', [{'op': 'design'}] + [button(b) for b in looks] + [button(362)], len(looks) + 1)
    colours = [100, 124, 112, 189, 217, 200, 248, 276, 307, 312, 151, 158, 155, 99, 125, 188, 218, 150, 159, 313]
    yield case('design, colours', [button(b) for b in colours] + [button(362)], len(colours))
    yield case('design, genders', [button(52), button(92), button(93), button(93), button(49), button(98),
                                   button(97), button(97), button(362)], 8)
    yield case('design, female wraps', [button(93), button(92), button(92), button(342), button(341), button(362)], 5,
               male=False)
    yield case('design, mouse', [button(37), button(40), button(0), button(361)], 0)
    yield case('design, randomize body', [button(321)], 0, draws=[1, 0, 1, 1, 0, 0, 1, 7, 9, 3])
    yield case('design, randomize head', [button(169)], 0, draws=[1, 1, 13, 5])
    yield case('design, randomize head twice', [button(169), button(169)], 1, draws=[0, 1, 3, 2, 1, 0, 24, 6])
    yield case('design, artificial', [button(92), button(93), button(97), button(98), button(342), button(362)], 4,
               artificial=True, draws=[7, 3, 4])
    # SkippyNPC.tick: RandomFunction.random(100) < 15.
    for draw in [0, 14, 15, 99]:
        yield case(f'skippy tick draw {draw}', [{'op': 'skippyTick'}], 0, draws=[draw])
    # SkipTutorialDialogue.
    skip = [{'op': 'register', 'class': SKIP_CLASS}, {'op': 'openId', 'key': SKIPPY, 'npc': 0}]
    yield case('skippy: skip', skip + [C, O(1)], 3, npcs=[SKIPPY] + HINT_NPCS, attrs={'tutorial:stage': 3},
               hintSlots=[6])
    yield case('skippy: open', skip, 1, npcs=[SKIPPY] + HINT_NPCS)
    yield case('skippy: options', skip + [C], 2, npcs=[SKIPPY] + HINT_NPCS)
    yield case('skippy: no thanks', skip + [C, O(2)], 3, npcs=[SKIPPY] + HINT_NPCS)
    yield case('skippy: skip, no magic instructor', skip + [C, O(1)], 3, npcs=[SKIPPY])
    yield case('skippy: skip, then close', skip + [C, O(1), {'op': 'close'}], None, npcs=[SKIPPY] + HINT_NPCS)
    # TutorialMagicTutorDialogue.
    define = {'op': 'define', 'class': MAGIC_CLASS}
    world = dict(npcs=[TERROVA] + HINT_NPCS)
    yield case('magic: registration', [define], 0, **world)
    yield case('magic: leave', [define, talk(TERROVA), C, O(1), C], 4, attrs={'tutorial:stage': 71},
               defaultClan=True, hintSlots=[2], **world)
    yield case('magic: talk at 71', [define, talk(TERROVA)], 1, attrs={'tutorial:stage': 71}, **world)
    yield case('magic: leave options', [define, talk(TERROVA), C], 2, attrs={'tutorial:stage': 71}, **world)
    yield case('magic: leave chosen', [define, talk(TERROVA), C, O(1)], 3, attrs={'tutorial:stage': 71}, **world)
    yield case('magic: leave, no default clan', [define, talk(TERROVA), C, O(1), C], 4,
               attrs={'tutorial:stage': 71, 'tutorial:hinticon': 3}, **world)
    yield case('magic: leave with rules', [define, talk(TERROVA), C, O(1), C], 4,
               attrs={'tutorial:stage': 71}, rules=True, **world)
    yield case('magic: not yet', [define, talk(TERROVA), C, O(2), C], 4, attrs={'tutorial:stage': 71}, **world)
    yield case('magic: hello', [define, talk(TERROVA), C, C], 3, attrs={'tutorial:stage': 67}, **world)
    yield case('magic: spell list', [define, talk(TERROVA), C, C], 2, attrs={'tutorial:stage': 69}, **world)
    yield case('magic: more runes', [define, talk(TERROVA), C], 1, attrs={'tutorial:stage': 70},
               inventory={str(AIR): 3}, **world)
    yield case('magic: has runes', [define, talk(TERROVA)], 1, attrs={'tutorial:stage': 70},
               inventory={str(AIR): 3, str(MIND): 1}, **world)
    yield case('magic: another stage', [define, talk(TERROVA)], 1, attrs={'tutorial:stage': 12}, **world)
    both = dict(xpRates=True, ironmanOption=True, **world)
    yield case('magic: inauthentic', [define, talk(TERROVA), C], 2, attrs={'tutorial:stage': 71}, **both)
    yield case('magic: xp rate', [define, talk(TERROVA), C, O(1), O(2), C], 4, attrs={'tutorial:stage': 71}, **both)
    yield case('magic: xp rate 5', [define, talk(TERROVA), C, O(1), O(3), C, O(1), O(1), C], 7,
               attrs={'tutorial:stage': 71}, **both)
    yield case('magic: ironman', [define, talk(TERROVA), C, O(2), O(2), C, C], 4, attrs={'tutorial:stage': 71}, **both)
    yield case('magic: ironman ultimate', [define, talk(TERROVA), C, O(2), O(3), C, C], 6,
               attrs={'tutorial:stage': 71}, **both)
    yield case('magic: ironman none', [define, talk(TERROVA), C, O(2), O(1), C], 5, attrs={'tutorial:stage': 71},
               **both)
    yield case('magic: ironman only', [define, talk(TERROVA), C, O(1)], 3, attrs={'tutorial:stage': 71},
               ironmanOption=True, **world)
    yield case('magic: inauthentic leave', [define, talk(TERROVA), C, O(3), C, O(1), C], 6,
               attrs={'tutorial:stage': 71}, **both)
