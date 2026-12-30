"""Cases for curator-haig-halen-dialogue: what the original CuratorHaigHalenDialogue (and the file it opens) does, recorded by
oracle/curator-haig-halen-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, `inventory`, `attrs`, ...) plus the quest
kit's `questClasses` (TheDigSite, registered through ClassScanner's QUEST branch) and `questStages`. Actions:
`register` (the dialogue), `openId` (Talk-to), `openArgs`, `handle` (Continue; an option is its button).
"""

ITEMS = {'unstamped': 682, 'sealed': 683}
UNSTACKABLE = list(ITEMS.values())
STACKABLE = []

NEEDED_EVENTS = ['remove', 'add', 'ContentAPI.removeItem', 'ContentAPI.addItemOrDrop', 'ContentAPI.inInventory', 'finishTask', 'diaryComplete', 'username']

CLASS = 'content.region.misthalin.varrock.quest.shieldofarrav.CuratorHaigHalenDialogue'
QUEST = 'content.region.misthalin.digsite.quest.thedigsite.TheDigSite'
NPCS = [646]
INDEX = 47            # TheDigSite's index

REGISTER = {'op': 'register', 'class': CLASS}
TALK = {'op': 'openId', 'key': NPCS[0], 'npc': 0}
START = [REGISTER, TALK]
P = '/save:quest:thedigsite-'


def H(b):
    return {'op': 'handle', 'b': b}


def O(n):
    """Option n of an options interface: its button n + 1 (the first line is the title)."""
    return H(n + 1)


def C(n):
    return [H(1)] * n


def case(name, actions, sweep=None, stage=0, registered=True, attrs=None, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', NPCS)
    out.setdefault('unstackable', UNSTACKABLE)
    out.setdefault('stackable', STACKABLE)
    out['questClasses'] = [QUEST] if registered else []
    out['questStages'] = {str(INDEX): stage}
    if attrs:
        out['attrs'] = attrs
    return out, sweep


def walk(name, depth, swept=(), actions=START, **kw):
    """`actions`, then Continue up to `depth` times: one case per prefix (the last a Continue past the end); the
    prefixes whose Continue count is in `swept` sweep their last action."""
    make = cur if 'soa_stage' in kw else case
    for n in range(depth + 1):
        path = actions + C(n)
        yield make(f'{name}: {n} continues', path, len(path) - 1 if n in swept else None, **kw)


def held(*names):
    return dict(inventory={str(ITEMS[n]): 1 for n in names})


ARRAV = ['SHIELD_OF_ARRAV', 29, 28, 1, 145, 0, 1, 7]
GOLEM = ['THE_GOLEM', 70, 69, 1, 437, 0, 1, 10]


def cur(name, actions, sweep=None, soa=None, golem=None, soa_stage=None, **kw):
    soa = soa_stage if soa is None else soa
    defs, stages = [], {}
    if soa is not None:
        defs.append(ARRAV)
        stages['29'] = soa
    if golem is not None:
        defs.append(GOLEM)
        stages['70'] = golem
    out, sweep = case(name, actions, sweep, **kw)
    if defs:
        out['questDefinitions'] = defs
        out['questStages'].update({k: v for k, v in stages.items()})
    return out, sweep


def cases():
    yield case('opened with nothing', [REGISTER, {'op': 'openArgs', 'key': NPCS[0], 'args': []}], 1)
    yield from walk('the greeting', 1, (0, 1))
    menu = START + C(1)
    for n, depth in ((1, 6), (2, 3)):
        yield from walk(f'topic {n}', depth, (0, depth), menu + [O(n)])
    yield case('an unlisted button', menu + [H(9)], None)
    # The diary task: 50 quest points, done or not.
    yield case('50 quest points', START, 1, questPoints=50)
    yield case('49 quest points', START, 1, questPoints=49)
    yield case('50 quest points, the task done', START, 1, questPoints=50, diaryComplete=True)
    # The Dig Site's letter.
    LETTER = held('unstamped')
    yield from walk('stage 1 with the letter', 8, (0, 3, 5, 6, 7, 8), stage=1, **LETTER)
    yield case('stage 1 with the letter: the removal refused', START + C(6), 6, stage=1, room=0, **LETTER)
    yield case('stage 1 with the letter: back to the topics', START + C(7) + [O(1)] + C(2), None, stage=1, **LETTER)
    yield case('stage 1 without the letter', START + C(1), None, stage=1)
    yield case('stage 1 with the sealed letter', START + C(1), None, stage=1, **held('sealed'))
    yield case('stage 2 with the letter', START + C(1), None, stage=2, **LETTER)
    yield from walk('stage 2, the sealed letter lost', 3, (0, 2, 3), menu + [O(3)], stage=2)
    yield case('stage 2, the sealed letter held', menu + [O(3)], None, stage=2, **held('sealed'))
    yield case('stage 2, the sealed letter banked', menu + [O(3)], None, stage=2, bankItems={'683': 1})
    yield case('stage 3: the topics', menu + [O(3)], None, stage=3)
    # The Shield of Arrav and The Golem topics, shown (never chosen).
    yield cur('Shield of Arrav at 70', START + C(1), 1, soa=70)
    yield cur('Shield of Arrav at 70: the news', START + C(1) + [O(1)] + C(1), None, soa=70)
    yield cur('Shield of Arrav at 60', START + C(1), None, soa=60)
    yield cur('The Golem at 3', START + C(1), 1, golem=3)
    yield cur('both, the letter lost', START + C(1) + [O(2)] + C(1), None, soa=70, golem=3, stage=2)
    # CuratorHaigHalenSOADialogue (the topic at 70: its third option).
    soa = START + C(1) + [O(3)]
    SOA_ITEMS = UNSTACKABLE + [763, 765, 11173, 11174]
    PSH = {'inventory': {'763': 1}, 'unstackable': SOA_ITEMS}
    BSH = {'inventory': {'765': 1}, 'unstackable': SOA_ITEMS}
    yield from walk('the Shield of Arrav: the Phoenix half', 13, tuple(range(14)), soa, soa_stage=70, **PSH)
    yield from walk('the Shield of Arrav: the Black Arm half', 13, (5, 11, 12, 13), soa, soa_stage=70,
                    attrs={'black-arm-gang': True}, **BSH)
    yield cur('the Shield of Arrav: the removal refused', soa + C(12), len(soa) + 11, soa=70, remove=False, **PSH)
    yield cur('the Shield of Arrav: full', soa + C(13), len(soa) + 11, soa=70, room=0, **PSH)
    yield from walk('the Shield of Arrav: no half', 5, tuple(range(6)), soa, soa_stage=70)
    yield cur('the Shield of Arrav: both halves', soa + C(2), None, soa=70, inventory={'763': 1, '765': 1},
              unstackable=SOA_ITEMS)
    yield cur('unregistered: the Shield of Arrav', START + C(1) + [O(3)] + C(1), None, soa=70, registered=False)
    yield case('unregistered: stage 1 with the letter', START + C(8), None, stage=1, registered=False, **LETTER)
