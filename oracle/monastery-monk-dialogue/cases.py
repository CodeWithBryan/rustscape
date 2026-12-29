"""Cases for monastery-monk-dialogue: what the original MonasteryMonkListener (and the MonasteryMonkDialogue it opens with `NPC(281)`) does, recorded by its
generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, items, ...) plus the quest kit's
`questClasses` (MonksFriend, registered through ClassScanner's QUEST branch) and `questStages`, and its `actions`:
`define` (class), `interact` (type, id, option, node), and the dialogue kit's `handle` (Continue; an option is its
button). `sweep` is the index of an action whose recorded calls each fail once in turn, or None.
"""

CLASS = 'content.region.kandarin.ardougne.quest.monksfriend.MonasteryMonkListener'
QUEST = 'content.region.kandarin.ardougne.quest.monksfriend.MonksFriend'
INDEX = 89  # MonksFriend's index
NPC_TYPE = 2  # IntType.NPC ordinal
NPC = 281

SCOPE = (
    'content/region/kandarin/ardougne/quest/monksfriend/MonasteryMonkNPC.kt compiled unchanged on JDK 11 with Kotlin 1.8.20 and '
    'ConstLib 1.4.28 over the listener kit with the quest kit overlay (oracle/quest-kit/stand-ins, MonksFriend '
    "registered through ClassScanner's QUEST branch) and the Kandarin quest kit (oracle/kandarin-quests-kit). "
    "The cases cover the registration (twice, and talking before it), talk-to at stages 0, 10, 50, 99, 100 and past it (the repository's stage read), Continues past the end, with failure sweeps. Not packet bytes, real interfaces or definitions, or a live session."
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
    for stage in [0, 10, 50, 99, 100, 101]:
        yield case(f'stage {stage}', TALK + C(2), 1 if stage in (0, 50, 100) else None, stage=stage)
