"""Cases for falador-squire-dialogue: what the original FaladorSquireDialogue and FaladorNodePlugin do, recorded by
oracle/falador-squire-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, inventory, freeSlots, skills) plus the quest
kit's `questClasses` (TheKnightsSword) and `questStages`, and the overlay's diary flags (diaryCanReplace,
diaryHasClaimed, diaryHasCompleted, diaryFlag, diaryGrant). Actions: `register`, `registerOption`, `openId`,
`openArgs`, `handle` (Continue; an option is its button), `sceneryOption` and `option` (an NPC's option).
`sweep` is the index of an action whose recorded calls each fail once in turn, or None.
"""

CLASS = 'content.region.asgarnia.falador.dialogue.FaladorSquireDialogue'
PLUGIN = 'content.region.asgarnia.falador.handlers.FaladorNodePlugin'
QUEST = 'content.region.asgarnia.falador.quest.TheKnightsSword'
NPC = 606
INDEX = 22
PORTRAIT, SWORD = 666, 667

NEEDED_EVENTS = ['diaryCanReplace', 'diaryHasClaimed', 'diaryHasCompleted', 'diaryFlagRewarded',
                 'diaryGrantReplacement', 'groundCreatePlayer', 'sceneryHandlerPut', 'npcHandlerPut', 'skillLevel']

SETUP = [{'op': 'register', 'class': CLASS}]
TALK = {'op': 'openId', 'key': NPC, 'npc': 0}


def H(b=1):
    return {'op': 'handle', 'b': b}


def O(n):
    """Option n of an options interface: its button n + 1."""
    return H(n + 1)


def C(n):
    return [H(1)] * n


def S(id, option, at):
    return {'op': 'sceneryOption', 'id': id, 'option': option, 'at': list(at)}


def case(name, actions, sweep=None, stage=0, registered=True, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', [NPC, 2290])
    out.setdefault('unstackable', [PORTRAIT, SWORD])
    out.setdefault('stackable', [995])
    out['questClasses'] = [QUEST] if registered else []
    out['questStages'] = {str(INDEX): stage}
    out.setdefault('questRandom', [0])  # Quest.finish's jingle draw (unseeded in the oracle)
    return out, sweep


def walk(name, prefix, steps, **kw):
    for n in range(len(steps) + 1):
        actions = prefix + steps[:n]
        yield case(f'{name} {n}', actions, len(actions) - 1, **kw)
    yield case(f'{name}: past the end', prefix + steps + [H()], None, **kw)


def cases():
    talk = SETUP + [TALK]
    chat = talk + [O(1)]
    # Stage 0: every topic.
    life = C(1) + [O(1)] + C(2)
    make = life + [O(2)] + C(4)
    yield from walk('stage 0: life, lost it', chat, life + [O(1)] + C(2))
    yield from walk('stage 0: life, angry', chat, life + [O(3)] + C(2))
    yield from walk('stage 0: the quest accepted', chat, make + [O(1)] + C(3) + [O(1)] + C(2))
    yield from walk('stage 0: the quest declined', chat, make + [O(1)] + C(3) + [O(2)] + C(2))
    yield from walk('stage 0: hope you find it', chat, make + [O(2)] + C(2))
    yield from walk('stage 0: a squire for me', chat, C(1) + [O(2)] + C(2))
    yield case('stage 0: button 9 at the topics', chat + life + [H(9)], None)
    yield case('stage 0: button 9 at the dwarves', chat + make + [H(9)], None)
    yield case('stage 0: button 9 at the first options', chat + C(1) + [H(9)], None)
    yield case('stage 0: no settings', chat + make + [O(1)] + C(1), None, settings=None)
    # The quest's other stages.
    for stage in (10, 20):
        yield from walk(f'stage {stage}', chat, C(3), stage=stage)
    yield from walk('stage 30', chat, C(2), stage=30)
    yield from walk('stage 40', chat, C(4), stage=40)
    yield from walk('stage 50: no portrait', chat, C(3), stage=50)
    yield from walk('stage 50: the portrait', chat, C(3), stage=50, inventory={str(PORTRAIT): 1})
    yield from walk('stage 60: no sword', chat, C(2), stage=60)
    yield from walk('stage 60: the sword', chat, C(4), stage=60, inventory={str(SWORD): 1})
    yield from walk('stage 60: the sword banked', chat, C(2), stage=60, bankItems={str(SWORD): 1})
    yield from walk('stage 100', chat, C(1), stage=100)
    yield case('stage 70', chat + C(1), None, stage=70)
    yield case('unregistered', chat, len(chat) - 1, registered=False)
    yield case('null npc', SETUP + [{'op': 'openArgs', 'key': NPC, 'args': [None]}], 1)
    yield case('open: button 9', talk + [H(9)], None)
    # The diary.
    diary = talk + [O(2)]
    yield from walk('diary: replacement', diary, C(2), diaryCanReplace=True)
    yield from walk('diary: doing good', diary, C(1) + [O(2)] + C(2))
    yield from walk('diary: reward, not finished', diary, C(1) + [O(1)] + C(2))
    yield from walk('diary: reward, claimed', diary, C(1) + [O(1)] + C(2), diaryHasClaimed=True)
    yield from walk('diary: reward claimed now', diary, C(1) + [O(1)] + C(12), diaryHasCompleted=True)
    for claimed in (False, True):
        shift = 1 if claimed else 0
        flags = {'diaryHasClaimed': True} if claimed else {}
        q = C(1) + [O(3)] + C(1)
        yield from walk(f'diary: what is it ({claimed})', diary, q + [O(1 + shift)] + C(3), **flags)
        yield from walk(f'diary: rewards ({claimed})', diary, q + [O(2 + shift)] + C(3), **flags)
        yield from walk(f'diary: claim ({claimed})', diary, q + [O(3 + shift)] + C(3), **flags)
        yield from walk(f'diary: see you ({claimed})', diary, q + [O(4 + shift)] + C(1), **flags)
        yield case(f'diary: button 9 ({claimed})', diary + q + [H(9)], None, **flags)
        yield case(f'diary: button 0 ({claimed})', diary + q + [H(0)], None, **flags)
    yield from walk('diary: the shield', diary, C(1) + [O(3)] + C(1) + [O(1)] + C(6), diaryHasClaimed=True)
    yield case('diary: button 9', diary + C(1) + [H(9)], None)
    # FaladorNodePlugin.
    reg = [{'op': 'registerOption', 'class': PLUGIN}]
    yield case('plugin: registration', reg, 0)
    cup = (2985, 3367, 2)
    yield case('cupboard: open', reg + [S(2271, 'open', cup)], 1)
    yield case('cupboard: shut', reg + [S(2272, 'shut', cup)], 1)
    yield case('cupboard: search', reg + [S(2272, 'search', cup)], 1)
    yield case('cupboard: search, held', reg + [S(2272, 'search', cup)], 1, inventory={str(PORTRAIT): 1})
    yield case('cupboard: search, full', reg + [S(2272, 'search', cup)], 1, freeSlots=0)
    yield case('cupboard: search, Continue', reg + [S(2272, 'search', cup), H()], None)
    yield case('cupboard: another option', reg + [S(2272, 'open', cup)], 1)
    yield case('mine cart', reg + [S(5020, 'ride', (3000, 9800, 0))], 1)
    for level in (1, 41):
        yield case(f'crevice at agility {level}', reg + [S(30868, 'squeeze-through', (3034, 9806, 0))], 1,
                   skills={'16': level})
    yield case('estate door', reg + [S(11708, 'close', (2981, 3370, 0))], 1)
    yield case('park npc', reg + [{'op': 'option', 'npc': 1, 'option': 'talk-to'}], 1)
