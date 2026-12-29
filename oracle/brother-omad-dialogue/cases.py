"""Cases for brother-omad-dialogue: what the original BrotherOmadListener (and the BrotherOmadDialogue it opens with `NPC(279)`) does, recorded by its
generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, items, ...) plus the quest kit's
`questClasses` (MonksFriend, registered through ClassScanner's QUEST branch) and `questStages`, and its `actions`:
`define` (class), `interact` (type, id, option, node), and the dialogue kit's `handle` (Continue; an option is its
button). `sweep` is the index of an action whose recorded calls each fail once in turn, or None.
"""

CLASS = 'content.region.kandarin.ardougne.quest.monksfriend.BrotherOmadListener'
QUEST = 'content.region.kandarin.ardougne.quest.monksfriend.MonksFriend'
INDEX = 89  # MonksFriend's index
NPC_TYPE = 2  # IntType.NPC ordinal
NPC = 279

SCOPE = (
    'content/region/kandarin/ardougne/quest/monksfriend/BrotherOmadNPC.kt compiled unchanged on JDK 11 with Kotlin 1.8.20 and '
    'ConstLib 1.4.28 over the listener kit with the quest kit overlay (oracle/quest-kit/stand-ins, MonksFriend '
    "registered through ClassScanner's QUEST branch) and the Kandarin quest kit (oracle/kandarin-quests-kit). "
    "The cases cover the registration (twice, and talking before it), talk-to at every stage the file reads (0 with the answers of both menus and the start; 10 with the blanket held or not, the blanket taken and stage 20; 20 with every answer of both menus, stage 30; 30; 40; 41 and 42; 50, the law runes line; others), closing mid-way and Continues past the end, with failure sweeps. The party (commenceMonkParty: RegionManager.getNpc and a Pulser pulse, at the end of stage 50's talk and at once at 100) is recorded as the kit's stand-ins answer it, its body unrun. Not packet bytes, real interfaces or definitions, or a live session."
)

# Recorded call names the corpus must reach (the generator fails without them).
NEEDED_EVENTS = ['listen.add']

DEFINE = {'op': 'define', 'class': CLASS}
TALK = [DEFINE, {'op': 'interact', 'type': NPC_TYPE, 'id': NPC, 'option': 'talk-to', 'node': ['npc', 0]}]


def H(*bs):
    return [{'op': 'handle', 'b': b} for b in bs]


def C(n=1):
    return H(*[1] * n)


def case(name, actions, sweep=None, stage=0, registered=True, **world):
    out = dict(name=name, actions=actions)
    out.setdefault('npcs', [NPC])
    out['questClasses'] = [QUEST] if registered else []
    out['questStages'] = {str(INDEX): stage}
    out.update(world)
    return out, sweep


def cases():
    yield case('registration', [DEFINE], 0)
    yield case('defined twice', [DEFINE, DEFINE])
    yield case('before registration', TALK[1:])
    yield case('another option', [DEFINE, {'op': 'interact', 'type': NPC_TYPE, 'id': NPC, 'option': 'attack',
                                            'node': ['npc', 0]}])
    yield case('unregistered quest', TALK + C(3), None, registered=False)
    s0 = TALK + C(2)
    yield case('stage 0 busy', s0 + H(3) + C(2), len(s0))
    yield case('stage 0 why', s0 + H(2) + C(4), len(s0))
    s0b = s0 + H(2) + C(4)
    yield case('stage 0 sorry', s0b + H(3) + C(2), len(s0b))
    yield case('stage 0 help', s0b + H(2) + C(4), len(s0b))
    yield case('stage 0 closed', s0 + [{'op': 'close'}] + C(1))
    yield case('stage 10 no blanket', TALK + C(5), 1, stage=10)
    yield case('stage 10 blanket', TALK + C(7), 1, stage=10, inventory={'90': 1})
    s20 = TALK + C(7)
    yield case('stage 20 enjoy', s20 + H(3) + C(2), len(s20), stage=20)
    yield case('stage 20 who', s20 + H(2) + C(2), len(s20), stage=20)
    s20b = s20 + H(2) + C(2)
    for b, name in [(2, 'no time'), (3, 'where'), (4, 'party')]:
        yield case(f'stage 20 {name}', s20b + H(b) + C(3), len(s20b), stage=20)
    for stage in [30, 40, 41, 42]:
        yield case(f'stage {stage}', TALK + C(4), 1, stage=stage)
    yield case('stage 50', TALK + C(6), 1, stage=50)
    yield case('stage 100', TALK + C(1), 1, stage=100)
    for stage in [5, 60, 99]:
        yield case(f'stage {stage}', TALK + C(1), None, stage=stage)
