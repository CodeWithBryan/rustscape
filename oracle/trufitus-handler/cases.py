"""Cases for trufitus-handler: what the original TrufitusHandler (and the TrufitusJunglePotionDialogueFile it opens,
with JunglePotionListeners' `giveHerb`) does, recorded by its generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (items: [id, amount] per item node, npcs, inventory,
`male`, ...) plus the quest kit's `questClasses` (JunglePotion, registered through ClassScanner's QUEST branch) and
`questStages`, and its `actions`: `define` (class), `interact` (type, id, option, node), `use` (type, usedId, withId,
used, with) and the dialogue kit's `handle` (Continue; an option is its button). `sweep` is the index of an action
whose recorded calls each fail once in turn, or None.
"""

CLASS = 'content.region.karamja.handlers.TrufitusHandler'
QUEST = 'content.region.karamja.quest.junglepotion.JunglePotion'
INDEX = 81  # JunglePotion's index
NPC_TYPE = 2  # IntType.NPC ordinal
TRUFITUS = 740

SCOPE = (
    'content/region/karamja/handlers/TrufitusHandler.kt with content/region/karamja/quest/junglepotion/'
    "TrufitusJPDialogue.kt and JunglePotionListeners.kt (its companion giveHerb) compiled unchanged on JDK 11 with "
    'Kotlin 1.8.20 and ConstLib 1.4.28 over the listener kit with the quest kit overlay (oracle/quest-kit/stand-ins, '
    "JunglePotion registered through ClassScanner's QUEST branch), the Kandarin quest kit and the Jungle Potion kit "
    '(oracle/jungle-potion-kit: Node casts, compile-only Animation.getDuration, RandomFunction.roll as original text). '
    'The cases cover the registration (twice, and talking before it), talk-to at every stage the file names a label '
    'for (0 to 11, 100) and stages it does not, the stage-0 conversation down every option and path between its menus '
    '(the quest started; a male and a female player), each herb asked for with the clean herb held or not, each herb '
    'picked and handed over (the clean herb taken and the next stage, a grimy one held, none held), the clue answers, '
    'the last herb finishing the quest, and every item used on Trufitus at the stages each branch reads (the check '
    'labels, giveHerb with each coin draw, the dirty-herb and no-use answers), closing mid-way and Continues past the '
    'end, with failure sweeps. Not JunglePotionListeners\' searches (a live-only binding), packet bytes, real '
    'interfaces or definitions, or a live session.'
)

NEEDED_EVENTS = ['listen.add', 'listen.addUseAny', 'ContentAPI.inInventory', 'ContentAPI.removeItem',
                 'removeItem', 'ContentAPI.addItemOrDrop', 'RANDOM.nextInt']

DEFINE = {'op': 'define', 'class': CLASS}
TALK = [DEFINE, {'op': 'interact', 'type': NPC_TYPE, 'id': TRUFITUS, 'option': 'talk-to', 'node': ['npc', 0]}]
COINS = 995
HERBS = [(1526, 1525), (1528, 1527), (1530, 1529), (1532, 1531), (1534, 1533)]
ITEMS = [i for pair in HERBS for i in pair]


def use(item):
    return [DEFINE, {'op': 'use', 'type': NPC_TYPE, 'usedId': item, 'withId': TRUFITUS, 'used': ['item', 0],
                     'with': ['npc', 0]}]


def H(*bs):
    return [{'op': 'handle', 'b': b} for b in bs]


def C(n=1):
    return H(*[1] * n)


def case(name, actions, sweep=None, stage=0, registered=True, item=None, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', [TRUFITUS])
    if item is not None:
        out.setdefault('items', [[item, 1]])
    out.setdefault('unstackable', ITEMS)
    out.setdefault('stackable', [COINS])
    out.setdefault('questRandom', [0])
    out['questClasses'] = [QUEST] if registered else []
    out['questStages'] = {str(INDEX): stage}
    return out, sweep


END = C(6)  # Continues past the end


def tree():
    """The stage-0 conversation: (name, path) for every menu path, the path ending where its branch ends."""
    s0 = TALK + C(2)
    bwana = lambda p: p + H(2) + C(2)
    peace = lambda p: bwana(p) + H(2) + C(2)
    prop = lambda p: peace(p) + H(2) + C(4)
    yes = lambda p: p + H(2) + C(4)
    out = []
    for via, base in [('', s0), ('bwo ', s0 + H(3) + C(2))]:
        b = bwana(base) if not via else base + H(2) + C(2)
        out.append((via + 'bwana edgy', b + H(3) + C(4)))
        pc = b + H(2) + C(2)
        out.append((via + 'peace busy', pc + H(3) + C(5)))
        pr = pc + H(2) + C(4)
        out.append((via + 'prop notime', pr + H(3) + C(5)))
        y = yes(pr)
        out.append((via + 'prop yes notready', y + H(2) + C(3)))
        out.append((via + 'prop yes accepted', y + H(3) + C(6)))
    nice_direct = s0 + H(4) + C(3)
    nice_bwo = s0 + H(3) + C(2) + H(3) + C(3)
    for via, n in [('nice', nice_direct), ('bwo nice', nice_bwo)]:
        out.append((via + ' notime', n + H(3) + C(5)))
        y = yes(n)
        out.append((via + ' yes notready', y + H(2) + C(3)))
        out.append((via + ' yes accepted', y + H(3) + C(6)))
    return out


def cases():
    yield case('registration', [DEFINE], 0)
    yield case('defined twice', [DEFINE, DEFINE])
    yield case('before registration', TALK[1:])
    yield case('talk', TALK, 1)
    yield case('talk unregistered', TALK + C(3), None, registered=False)
    for n in range(4):
        yield case(f'stage 0 continues {n}', TALK + C(n), len(TALK) + n - 1 if n else 1)
    for name, path in tree():
        yield case(f'stage 0 {name}', path + END, len(path) - 1)
        yield case(f'stage 0 {name} female', path + END, None, male=False)
    yield case('stage 0 accepted unregistered', tree()[4][1] + END, None, registered=False)
    yield case('stage 0 closed', TALK + C(2) + [{'op': 'close'}] + C(2))
    # Each herb: asked for (stage 2n+1) with the clean herb held or not; picked (2n+2): the check and the clue.
    for n, (clean, grimy) in enumerate(HERBS):
        ask, picked = 2 * n + 1, 2 * n + 2
        yield case(f'herb {n} asked', TALK + C(1) + END, len(TALK) + 1, stage=ask)
        yield case(f'herb {n} asked, clean held', TALK + C(1) + END, len(TALK) + 1, stage=ask,
                   inventory={str(clean): 1})
        yield case(f'herb {n} asked, grimy held', TALK + C(1) + END, None, stage=ask, inventory={str(grimy): 1})
        check = TALK + C(1) + H(2)
        yield case(f'herb {n} picked, clean held', check + END, len(check) - 1, stage=picked,
                   inventory={str(clean): 1})
        yield case(f'herb {n} picked, two clean held', check + END, None, stage=picked,
                   inventory={str(clean): 2})
        yield case(f'herb {n} picked, grimy held', check + END, len(check) - 1, stage=picked,
                   inventory={str(grimy): 1})
        yield case(f'herb {n} picked, none held', check + END, len(check) - 1, stage=picked)
        yield case(f'herb {n} picked, both held', check + END, None, stage=picked,
                   inventory={str(clean): 1, str(grimy): 1})
        yield case(f'herb {n} clue', TALK + C(1) + H(3) + END, len(TALK) + 1, stage=picked)
        yield case(f'herb {n} picked, closed', TALK + C(1) + [{'op': 'close'}] + C(2), None, stage=picked)
    yield case('the last herb unregistered', TALK + C(1) + H(2) + END, None, stage=10, registered=False,
               inventory={str(1534): 1})
    for stage in [11, 100]:
        yield case(f'stage {stage}', TALK + END, 1, stage=stage)
    for stage in [12, 50, 99, 101, -1]:
        yield case(f'stage {stage}', TALK + END, None, stage=stage)
    # Items used on Trufitus.
    for n, (clean, grimy) in enumerate(HERBS):
        ask, picked = 2 * n + 1, 2 * n + 2
        for stage in sorted({0, ask - 1, ask, picked, picked + 1, 11, 50, 100, 101}):
            held = {str(clean): 1}
            yield case(f'clean herb {n} used at {stage}', use(clean) + END, 1, stage=stage, item=clean,
                       inventory=held, draws=[stage % 5], bank={'remove': True})
        for draw in range(5):
            yield case(f'clean herb {n} given, draw {draw}', use(clean) + END, None, stage=100, item=clean,
                       inventory={str(clean): 1}, draws=[draw], bank={'remove': True})
        yield case(f'clean herb {n} given, not removed', use(clean) + END, 1, stage=100, item=clean, inventory={})
        yield case(f'clean herb {n} given, full', use(clean) + END, None, stage=100, item=clean,
                   inventory={str(clean): 1, **{str(2000 + i): 1 for i in range(27)}}, draws=[3],
                   unstackable=ITEMS + [2000 + i for i in range(27)], bank={'remove': True})
        for stage in sorted({0, ask, picked, picked + 1, 100}):
            yield case(f'grimy herb {n} used at {stage}', use(grimy) + END, 1 if stage == picked else None,
                       stage=stage, item=grimy, inventory={str(grimy): 1})
    for item in [COINS, 1925]:
        yield case(f'item {item} used', use(item) + END, 1, item=item, inventory={str(item): 1})
    yield case('used before registration', use(1526)[1:], None, item=1526)
