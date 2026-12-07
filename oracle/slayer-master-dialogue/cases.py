"""Cases for slayer-master-dialogue: what the original SlayerMasterDialogue does, recorded by
oracle/slayer-master-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, attrs, inventory, ...) plus the quest kit's
(`questDefinitions`, `questStages`) and this port's stand-ins' keys: `levels` (static levels: Skillcape.isMaster
reads Slayer's), `slayer` (the SlayerManager stand-in's state: started, taskName, amount, tip, next),
`masterRequirements`, `sameTask`, `hasItem`, `diaryCanClaim`, `diaryCanReplace`, `diaryGrant`, and the kit's
`shop`, `freeSlots`, `unstackable` and `bank` (its "skillcape" flag). Actions: `register`, `openId` (Talk-to),
`openArgs` (open(id, args...)), `handle` (Continue is button 1, option k is button k + 1), `close`.
"""

CLASS = 'content.global.skill.slayer.SlayerMasterDialogue'
TURAEL, MAZCHNA, VANNAKA, CHAELDAR, SUMONA, DURADEL = 8273, 8274, 1597, 1598, 7780, 8275
ANMA = 33  # Animal Magnetism's index (AnimalMagnetism: Quest(Quests.ANIMAL_MAGNETISM, 33, 32, 1))
GEM, MITHRIL_AXE, HOLY_SYMBOL, BLESSED_AXE = 4155, 1355, 1718, 10491

# Recorded call names the corpus must reach.
NEEDED_EVENTS = ['slayerHasStarted', 'slayerHasTask', 'slayerGenerate', 'slayerTaskName', 'slayerAmount',
                 'slayerTask', 'masterHasRequirements', 'masterHasSameTask', 'hasItem', 'removeAll',
                 'diaryCanClaim', 'diaryCanReplace', 'diaryGrantReplacement', 'staticLevel', 'skillcapePurchase',
                 'openShop', 'freeSlots', 'add', 'containsItem']

REGISTER = {'op': 'register', 'class': CLASS}
TALK = {'op': 'openId', 'key': TURAEL, 'npc': 0}
C = {'op': 'handle', 'b': 1}


def O(k):
    """Option k of an options interface."""
    return {'op': 'handle', 'b': k + 1}


NEXT = {'taskName': 'goblin', 'amount': 17, 'tip': ['Goblins are found everywhere.', 'Bring food.']}
FRESH = {'started': False, 'amount': 0, 'next': NEXT}
STARTED = {'started': True, 'amount': 0, 'next': NEXT}
HUNTING = {'started': True, 'taskName': 'monkey', 'amount': 5, 'tip': ['Monkeys are fast.'], 'next': NEXT}


def case(name, actions, sweep=None, npc=TURAEL, stage=0, slayer=FRESH, quest=True, **world):
    out = dict(name=name, actions=actions)
    out['npcs'] = [npc]
    # AnimalMagnetism overrides getConfig (varp 939: 0, 10 below 100, 150 from 28, 240 at 100); as a base-only
    # definition its configs give the same values at the stages these cases set.
    if quest:
        out['questDefinitions'] = [['ANIMAL_MAGNETISM', ANMA, 32, 1, 939, 0, 150, 240]]
    out['questStages'] = {str(ANMA): stage}
    out['slayer'] = dict(slayer)
    out.setdefault('levels', {'18': 1})
    out['unstackable'] = [GEM, MITHRIL_AXE, HOLY_SYMBOL, BLESSED_AXE, 995]
    out.update(world)
    return out, sweep


def talk(npc):
    return [REGISTER, {'op': 'openId', 'key': npc, 'npc': 0}]


def cases():
    start = talk(TURAEL)
    yield case('turael: greeting', start, 1)
    yield case('turael: options (fresh)', start + [C], 2)
    yield case('turael: no quest registered', start + [C], 2, quest=False)
    who = start + [C, O(1)]
    yield case('turael: who are you', who + [C, C], 3)
    teach = who + [C, C, O(1), C, C, C, C, C, O(1), C, C]
    yield case("turael: what's a slayer", who + [C, C, O(1), C, C, C, C], 5)
    yield case('turael: never heard of you', who + [C, C, O(2), C, C], 5)
    yield case('turael: sounds useless', who + [C, C, O(1), C, C, C, C, C, O(2), C, C], 13)
    yield case('turael: too weak to be taught', teach + [C, C], len(teach), masterRequirements=False)
    first = teach + [C, C]
    yield case('turael: first task', first + [C, C, C, C], len(first))
    yield case('turael: first task, no room', first + [C, C], len(first), freeSlots=0)
    yield case('turael: first task, nothing generated', first + [C], len(first),
               slayer={'started': False, 'amount': 0})
    yield case('turael: trade', start + [C, O(2), C, C], 4)
    yield case('turael: trade, no shop', start + [C, O(2), C, C], 4, shop=False)
    yield case('turael: nothing', start + [C, O(3), C], 3)
    # Started: another assignment.
    yield case('turael: options (started)', start + [C], 2, slayer=STARTED)
    assign = start + [C, O(1), C]
    yield case('turael: new task', assign + [C, O(2), C], 3, slayer=STARTED)
    yield case('turael: new task, tips', assign + [C, O(1), C, C], 4, slayer=STARTED)
    yield case('turael: re-roll a task', assign + [C], 3, slayer=HUNTING, sameTask=False)
    yield case('turael: still hunting', assign + [C], 3, slayer=HUNTING, sameTask=True)
    yield case('turael: too weak for another', assign, 3, slayer=STARTED, masterRequirements=False)
    yield case('turael: started, nothing', start + [C, O(3), C], 3, slayer=STARTED)
    yield case('turael: started, trade', start + [C, O(2), C, C], 4, slayer=STARTED)
    # Animal Magnetism.
    yield case('turael: quest 30 options', start + [C], 2, stage=30)
    quest = start + [C, O(4)]
    yield case('turael: about the trees', quest + [C, C, C, C, C, C], 7, stage=30)
    yield case('turael: about the trees, then again', quest + [C, C, C, C, C, C] + talk(TURAEL)[1:] + [C], None,
               stage=30)
    yield case('turael: quest 31 options', start + [C], 2, stage=31)
    yield case('turael: already have an axe', quest + [C, C], 3, stage=31, hasItem=True)
    yield case('turael: no mithril axe', quest + [C, C, C, C], 5, stage=31)
    yield case('turael: no holy symbol', quest + [C, C, C, C], 5, stage=31, inventory={str(MITHRIL_AXE): 1})
    yield case('turael: blessed axe', quest + [C, C, C, C], 5, stage=31,
               inventory={str(MITHRIL_AXE): 1, str(HOLY_SYMBOL): 1})
    yield case('turael: quest 31, option 4 at stage 30 band', start + [C, O(4), C], 2, stage=32)
    # The other masters.
    yield case('mazchna: still hunting', talk(MAZCHNA) + [C, O(1), C, C], 4, npc=MAZCHNA, slayer=HUNTING)
    yield case('mazchna: quest stage not read', talk(MAZCHNA) + [C], 2, npc=MAZCHNA, stage=30)
    yield case('chaeldar: greeting (old normal)', talk(CHAELDAR) + [C, O(1), C], 3, npc=CHAELDAR)
    yield case('sumona: new task', talk(SUMONA) + [C, O(1), C, C], 3, npc=SUMONA, slayer=STARTED)
    yield case('duradel: not a master', talk(DURADEL), 1, npc=DURADEL, levels={'18': 98})
    cape = talk(DURADEL)
    yield case('duradel: skillcape options', cape, 1, npc=DURADEL, levels={'18': 99})
    yield case('duradel: something else', cape + [O(2), C], 2, npc=DURADEL, levels={'18': 99})
    buy = cape + [O(1), C, C, O(1), C]
    yield case('duradel: buy the cape', buy + [C], len(buy) - 1, npc=DURADEL, levels={'18': 99},
               bank={'skillcape': True})
    yield case('duradel: cape refused', buy + [C], len(buy) - 1, npc=DURADEL, levels={'18': 99})
    yield case('duradel: no, thanks', cape + [O(1), C, C, O(2)], 4, npc=DURADEL, levels={'18': 99})
    # Vannaka: the diary.
    van = talk(VANNAKA)
    yield case('vannaka: options (fresh)', van + [C], 2, npc=VANNAKA)
    yield case('vannaka: options (started)', van + [C, O(1), C], 2, npc=VANNAKA, slayer=HUNTING)
    yield case('vannaka: started, nothing', van + [C, O(3), C], 3, npc=VANNAKA, slayer=STARTED)
    diary = van + [C, O(4), C]
    yield case('vannaka: diary options', diary, 3, npc=VANNAKA)
    yield case('vannaka: diary from started', van + [C, O(4), C], 3, npc=VANNAKA, slayer=STARTED)
    yield case('vannaka: diary what is it', diary + [O(1), C, C, C, C], 4, npc=VANNAKA)
    yield case('vannaka: diary rewards', diary + [O(2), C, C, C], 4, npc=VANNAKA)
    yield case('vannaka: diary claiming', diary + [O(3), C, C, C], 4, npc=VANNAKA)
    yield case('vannaka: diary see you', diary + [O(4), C], 4, npc=VANNAKA)
    yield case('vannaka: diary claim', diary + [C, C, C, C, C, C], 5, npc=VANNAKA, diaryCanClaim=True,
               diaryGrant=True)
    yield case('vannaka: diary replace', diary + [C], 3, npc=VANNAKA, diaryCanReplace=True)
    # Opening by id and the bad arguments.
    yield case('open by id: trade without an npc', [REGISTER, {'op': 'openArgs', 'key': TURAEL,
               'args': [TURAEL]}, C, O(2), C, C], 1)
    yield case('open by id: a boolean', [REGISTER, {'op': 'openArgs', 'key': TURAEL, 'args': [True]}])
    yield case('open by id: null', [REGISTER, {'op': 'openArgs', 'key': TURAEL, 'args': [None]}])
    yield case('open by id: no args', [REGISTER, {'op': 'openArgs', 'key': TURAEL, 'args': []}])
    yield case('not a master (70)', talk(70), None, npc=70)
    yield case('turael: close mid-way', start + [C, {'op': 'close'}, C], None)
