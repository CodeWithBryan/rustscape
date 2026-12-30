"""Cases for brother-cedric-dialogue: what the original BrotherCedricListener (and the BrotherCedricDialogue it opens with `NPC(280)`) does, recorded by its
generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, items, ...) plus the quest kit's
`questClasses` (MonksFriend, registered through ClassScanner's QUEST branch) and `questStages`, and its `actions`:
`define` (class), `interact` (type, id, option, node), and the dialogue kit's `handle` (Continue; an option is its
button). `sweep` is the index of an action whose recorded calls each fail once in turn, or None.
"""

CLASS = 'content.region.kandarin.ardougne.quest.monksfriend.BrotherCedricListener'
QUEST = 'content.region.kandarin.ardougne.quest.monksfriend.MonksFriend'
INDEX = 89  # MonksFriend's index
NPC_TYPE = 2  # IntType.NPC ordinal
NPC = 280

SCOPE = (
    'content/region/kandarin/ardougne/quest/monksfriend/BrotherCedricNPC.kt compiled unchanged on JDK 11 with Kotlin 1.8.20 and '
    'ConstLib 1.4.28 over the listener kit with the quest kit overlay (oracle/quest-kit/stand-ins, MonksFriend '
    "registered through ClassScanner's QUEST branch) and the Kandarin quest kit (oracle/kandarin-quests-kit). "
    "The cases cover the registration (twice, and talking before it), talk-to at every stage the file reads (below 30; 30, stage 40; 40 with the jug of water held or not, the jug taken and stage 41; 41 with both answers, stage 42; 42 with the logs held or not, the logs taken and stage 50; 50; 100; others), closing mid-way and Continues past the end, with failure sweeps. Not packet bytes, real interfaces or definitions, or a live session."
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
    yield case('stage 0', TALK + C(7), 1)
    yield case('stage 20', TALK + C(7), None, stage=20)
    yield case('stage 30', TALK + C(5), 1, stage=30)
    yield case('stage 40 no water', TALK + C(5), 1, stage=40)
    yield case('stage 40 water', TALK + C(6), 1, stage=40, inventory={'1937': 1})
    yield case('stage 40 two jugs', TALK + C(6), None, stage=40, inventory={'1937': 2})
    s41 = TALK + C(3)
    yield case('stage 41 no', s41 + H(2) + C(3), len(s41), stage=41)
    yield case('stage 41 yes', s41 + H(3) + C(3), len(s41), stage=41)
    yield case('stage 42 no logs', TALK + C(3), 1, stage=42)
    yield case('stage 42 logs', TALK + C(6), 1, stage=42, inventory={'1511': 1})
    yield case('stage 50', TALK + C(3), 1, stage=50)
    yield case('stage 100', TALK + C(2), 1, stage=100)
    yield case('stage 60', TALK + C(1), None, stage=60)
    yield case('closed', TALK + [{'op': 'close'}] + C(1), None, stage=30)
