"""Cases for examiner-dialogue: what the original ExaminerDialogue (and the ExaminerDialogueFile it opens) does,
recorded by oracle/examiner-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, `inventory`, `bankItems`, `attrs`, ...)
plus the quest kit's `questClasses` (TheDigSite, registered through ClassScanner's QUEST branch) and
`questStages`. Actions: `register` (the dialogue), `openId` (Talk-to), `openArgs`, `handle` (Continue; an
option is its button).
"""
from itertools import product

TROWEL = 676
UNSTAMPED = 682
SEALED = 683
CERTS = [691, 692, 693]
UNSTACKABLE = [TROWEL, UNSTAMPED, SEALED] + CERTS
STACKABLE = []

NEEDED_EVENTS = ['ContentAPI.addItemOrDrop', 'ContentAPI.removeItem', 'ContentAPI.inInventory',
                 'ContentAPI.inBank', 'ContentAPI.openInterface']

CLASS = 'content.region.misthalin.digsite.dialogue.ExaminerDialogue'
QUEST = 'content.region.misthalin.digsite.quest.thedigsite.TheDigSite'
NPCS = [618, 4566, 4567]
INDEX = 47            # TheDigSite's index

REGISTER = {'op': 'register', 'class': CLASS}
TALK = {'op': 'openId', 'key': NPCS[0], 'npc': 0}
START = [REGISTER, TALK]

P = '/save:quest:thedigsite-student'
# Per exam: the three questions' student answer attributes (question order) and the right visible option.
EXAMS = {
    1: ([P + 'greenexam1obtainanswer', P + 'brownexam1obtainanswer', P + 'purplexam1obtainanswer'], (0, 2, 1)),
    2: ([P + 'brownexam2obtainanswer', P + 'purplexam2obtainanswer', P + 'greenexam2obtainanswer'], (2, 0, 1)),
    3: ([P + 'purplexam3obtainanswer', P + 'greenexam3obtainanswer', P + 'brownexam3obtainanswer'], (0, 0, 2)),
}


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


def walk(name, actions, depth, swept=(), **kw):
    """`actions`, then Continue up to `depth` times: one case per prefix (the last a Continue past the end); the
    prefixes whose Continue count is in `swept` sweep their last action."""
    for n in range(depth + 1):
        path = actions + C(n)
        yield case(f'{name}: {n} continues', path, len(path) - 1 if n in swept else None, **kw)


def exam(picks):
    """From an exam's opening line: Continue to question 1 (its line, then the menu), answer; then each next
    question is the answer's line, "Okay, next question...", the question, the menu."""
    a, b, c = picks
    return C(2) + [O(a + 1)] + C(3) + [O(b + 1)] + C(3) + [O(c + 1)]


# The paths that end on each exam's opening line, by the stage (and world) that reaches it.
SEALED_INV = dict(inventory={str(SEALED): 1})
OPENINGS = {
    1: [('stage 2 with the sealed letter', START + C(4), dict(stage=2, **SEALED_INV)),
        ('stage 3 retry', START + C(2) + [O(1)] + C(1), dict(stage=3))],
    2: [('stage 4', START + C(2) + [O(1)] + C(1), dict(stage=4))],
    3: [('stage 5', START + C(2) + [O(1)] + C(1), dict(stage=5))],
}


def cases():
    # The fallback (stage 0 and stages no clause lists).
    yield from walk('stage 0: the fallback', START, 6, (0, 6))
    menu = START + C(6)
    yield from walk('the fallback: an exam', menu + [O(1)], 8, (1, 7, 8))
    yield from walk('the fallback: interesting', menu + [O(2)], 2, (1, 2))
    yield case('the fallback: an unlisted button', menu + [H(9)], len(menu))
    yield case('the fallback: an exam, a female player', menu + [O(1)] + C(8), None, male=False)
    for s in (13, 99, -1):
        yield case(f'stage {s}: the fallback', START + C(6) + [O(1)] + C(8), None, stage=s)
    yield case('unregistered: stage 5', START + C(3), None, stage=5, registered=False)
    yield case('opened with nothing', [REGISTER, {'op': 'openArgs', 'key': NPCS[0], 'args': []}], 1)
    for i, npc in enumerate(NPCS[1:], 1):
        yield case(f'npc {npc}: stage 100', [REGISTER, {'op': 'openId', 'key': npc, 'npc': i}] + C(2), None,
                   stage=100)

    # Stage 100.
    yield from walk('stage 100', START, 2, (0, 2), stage=100)
    for n, depth in ((1, 2), (2, 2)):
        yield from walk(f'stage 100: option {n}', START + C(2) + [O(n)], depth, (1, depth), stage=100)

    # Stages 6..12: Get digging, or a new trowel.
    for s in range(6, 13):
        yield from walk(f'stage {s} with a trowel', START, 1, (0,) if s == 6 else (), stage=s,
                        inventory={str(TROWEL): 1})
        yield from walk(f'stage {s} without a trowel', START, 2, (0, 1, 2) if s == 6 else (), stage=s)
    yield case('stage 8 with a banked trowel', START + C(2), 2, stage=8, bankItems={str(TROWEL): 1})

    # Stages 1, 2 (no sealed letter) and 3's openings.
    for s in (1, 2):
        yield from walk(f'stage {s}', START, 3, (0, 3), stage=s)
        lost = START + C(3) + [O(1)]
        yield from walk(f'stage {s}: letter lost, none anywhere', lost, 2, (0, 1, 2), stage=s)
        yield from walk(f'stage {s}: letter lost, held', lost, 2, (1,), stage=s, inventory={str(UNSTAMPED): 1})
        yield from walk(f'stage {s}: letter lost, banked', lost, 2, (1,), stage=s, bankItems={str(UNSTAMPED): 1})
        yield from walk(f'stage {s}: alright', START + C(3) + [O(2)], 2, (1,), stage=s)
        yield case(f'stage {s}: an unlisted button', START + C(3) + [H(9)], None, stage=s)
    yield case('stage 1 with the sealed letter', START + C(3), None, stage=1, **SEALED_INV)
    yield from walk('stage 2 with the sealed letter', START, 4, (2, 3), stage=2, **SEALED_INV)
    yield case('stage 2 with a banked sealed letter', START + C(3), None, stage=2, bankItems={str(SEALED): 1})
    yield from walk('stage 3', START, 2, (0, 2), stage=3)
    yield from walk('stage 3: not now', START + C(2) + [O(2)], 2, (1, 2), stage=3)
    yield case('stage 3: an unlisted button', START + C(2) + [H(9)], None, stage=3)

    # Stages 4 and 5's menus.
    for s in (4, 5):
        yield from walk(f'stage {s}', START, 2, (0, 2), stage=s)
        for n in (2, 3):
            yield from walk(f'stage {s}: option {n}', START + C(2) + [O(n)], 2, (1,), stage=s)
        yield from walk(f'stage {s}: trowel lost, held', START + C(2) + [O(4)], 2, (1,), stage=s,
                        inventory={str(TROWEL): 1})
        yield from walk(f'stage {s}: trowel lost', START + C(2) + [O(4)], 2, (1, 2), stage=s)
        yield case(f'stage {s}: an unlisted button', START + C(2) + [H(9)], None, stage=s)

    # The exams: every way through each with every answer known, a few with none or some known.
    for level, openings in OPENINGS.items():
        keys, right = EXAMS[level]
        known = {k: True for k in keys}
        for name, path, kw in openings:
            yield from walk(f'exam {level} from {name}: questions', path, 2, (2,), **kw)
            for picks in product(range(3), repeat=3):
                got = sum(p == r for p, r in zip(picks, right))
                yield case(f'exam {level} from {name}: answers {picks} ({got} right)', path + exam(picks) + C(6),
                           None, attrs=known, **kw)
            full = path + exam(right)
            yield from walk(f'exam {level} from {name}: all right', full, 6, (3, 4, 5, 6), attrs=known, **kw)
            yield from walk(f'exam {level} from {name}: nothing known', path + exam((0, 0, 0)), 4, (3,), **kw)
            for i, k in enumerate(keys):
                yield case(f'exam {level} from {name}: only answer {i + 1} known', full + C(6), None,
                           attrs={k: True}, **kw)
                yield case(f'exam {level} from {name}: answer {i + 1} unknown', path + exam(right) + C(6), None,
                           attrs={o: True for o in keys if o != k}, **kw)
            yield case(f'exam {level} from {name}: an unlisted answer button', path + C(2) + [H(9)], None, **kw)
        # The pass as a female player.
        name, path, kw = openings[0]
        full = path + exam(right) + C(6)
        yield case(f'exam {level}: all right, a female player', full, None, attrs=known, male=False, **kw)
