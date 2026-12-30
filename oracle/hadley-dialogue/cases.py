"""Cases for hadley-dialogue: what the original HadleyDialogue (and the HadleyDialogueFile it opens) does, recorded by
its generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, `inventory`, `male`, `serverName`, ...) plus
the quest kit's `questClasses` and its `actions`: `define` (class), `interact` (type, id, option, node), and the
dialogue kit's `handle` (Continue; an option is its button). `sweep` is the index of an action whose recorded calls
each fail once in turn, or None.
"""

CLASS = 'content.region.kandarin.quest.waterfall.HadleyDialogue'
QUEST = 'content.region.kandarin.quest.waterfall.WaterfallQuest'
NPC_TYPE = 2  # IntType.NPC ordinal
HADLEY = 302
BOOK = 292

SCOPE = (
    'content/region/kandarin/quest/waterfall/HadleyDialogue.kt compiled unchanged on JDK 11 with Kotlin 1.8.20 and '
    'ConstLib 1.4.28 over the listener kit with the quest kit overlay (oracle/quest-kit/stand-ins, WaterfallQuest '
    "registered through ClassScanner's QUEST branch) and the Kandarin quest kit (oracle/kandarin-quests-kit). The "
    'cases cover the registration (twice, and talking before it), talk-to with the Book on Baxtorian held (one or '
    'two) or not, a male and a female player (the "Sir" or "Lady" read when the conversation is built), '
    'every answer of the three menus and the paths between them, closing mid-way and Continues past '
    'the end, with failure sweeps. Not packet bytes, real interfaces or definitions, or a live session.'
)

# Recorded call names the corpus must reach (the generator fails without them).
NEEDED_EVENTS = ['listen.add', 'male', 'ContentAPI.inInventory']

DEFINE = {'op': 'define', 'class': CLASS}
TALK = [DEFINE, {'op': 'interact', 'type': NPC_TYPE, 'id': HADLEY, 'option': 'talk-to', 'node': ['npc', 0]}]


def H(*bs):
    return [{'op': 'handle', 'b': b} for b in bs]


def C(n=1):
    return H(*[1] * n)


def case(name, actions, sweep=None, **world):
    out = dict(name=name, actions=actions)
    out.setdefault('npcs', [HADLEY])
    out['questClasses'] = [QUEST]
    out['questStages'] = {}
    out.update(world)
    return out, sweep


TOUR = TALK + C(5)  # Hello, the tour (four pages), then the first menu
ELF = 6             # the elf king's pages before his menu
VISIT = 6           # the picnic spot's pages before its menu
TREASURE = 1


def cases():
    yield case('registration', [DEFINE], 0)
    yield case('defined twice', [DEFINE, DEFINE])
    yield case('before registration', TALK[1:])
    yield case('talk', TALK, 1)
    yield case('book held', TALK + C(3), len(TALK), inventory={str(BOOK): 1})
    yield case('two books held', TALK + C(2), None, inventory={str(BOOK): 2})
    for male in [True, False]:
        for n in range(6):
            yield case(f'tour male {male} {n}', TALK + C(n), len(TALK) + n - 1 if n else 1, male=male)
    # First menu: [elf king, visiting, treasure, bye] at buttons 2..5.
    yield case('bye', TOUR + H(5) + C(2), len(TOUR))
    yield case('elf king', TOUR + H(2) + C(ELF), len(TOUR))
    yield case('visiting', TOUR + H(3) + C(VISIT), len(TOUR))
    yield case('treasure', TOUR + H(4) + C(TREASURE), len(TOUR))
    elf = TOUR + H(2) + C(ELF)
    visit = TOUR + H(3) + C(VISIT)
    treasure = TOUR + H(4) + C(TREASURE)
    # The elf king's menu: [visiting, treasure, bye].
    for b, n in [(2, VISIT), (3, TREASURE), (4, 2)]:
        yield case(f'elf king then {b}', elf + H(b) + C(n), len(elf))
    # The picnic's menu: [elf king, treasure, bye].
    for b, n in [(2, ELF), (3, TREASURE), (4, 2)]:
        yield case(f'visiting then {b}', visit + H(b) + C(n), len(visit))
    # The treasure's menu: [elf king, visiting, bye].
    for b, n in [(2, ELF), (3, VISIT), (4, 2)]:
        yield case(f'treasure then {b}', treasure + H(b) + C(n), len(treasure))
    yield case('a full tour', elf + H(2) + C(VISIT) + H(3) + C(TREASURE) + H(4) + C(2), None)
    yield case('an unlisted button', TOUR + H(9), None)
    yield case('closed', TOUR + [{'op': 'close'}] + C(2), None)
