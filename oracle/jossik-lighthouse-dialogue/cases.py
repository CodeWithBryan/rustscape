"""Cases for jossik-lighthouse-dialogue: what the original does, recorded by its generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, attrs, items, ...) plus the kit's (`shop`,
`settings`, ...), the quest kit's (`questClasses`, `questStages`), the Horror from the Deep kit's (`inCombat`) and
its `actions`: `define` (class), `interact` (type, id, option, node) and the dialogue kit's and dialogue-dsl's
actions (oracle/content-kit/ListenerOps.java). `sweep` is the index of an action whose recorded calls each fail
once in turn, or None.
"""

CLASS = 'content.region.fremennik.lighthouse.quest.horror.JossikLighthouseDialogue'
QUEST = 'content.region.fremennik.lighthouse.quest.horror.HorrorFromTheDeep'
INDEX = 77  # HorrorFromTheDeep's index
NPC_TYPE = 2  # IntType.NPC ordinal
JOSSIK = 1335
COMBAT, BABY = 'dagFight', '/save:hftd:babyDag'  # HFTD_COMBAT and HFTD_BABY_DEAD

SCOPE = (
    'content/region/fremennik/lighthouse/quest/horror/JossikLighthouseDialogue.kt compiled unchanged on JDK 11 with '
    'Kotlin 1.8.20 and ConstLib 1.4.28 over the listener kit with the quest kit overlay (oracle/quest-kit/stand-ins, '
    "HorrorFromTheDeep registered through ClassScanner's QUEST branch, the quest's framework sources unchanged) and "
    'the Horror from the Deep stand-ins (oracle/horror-from-the-deep-kit: Entity.inCombat answering the case, '
    'DagannothCutscene and DagannothBossCutscene recording their start). The cases cover the registration (twice, '
    'and talking before it), talk-to at stages 0, 4, 5 (the baby alive or dead), 100 and others, refused in combat '
    'or in the boss fight at each, each conversation to its cutscene or end, closing mid-way and Continues past the '
    'end, with failure sweeps. Not the cutscenes themselves, packet bytes, real interfaces or a live session.'
)

# Recorded call names the corpus must reach (the generator fails without them).
NEEDED_EVENTS = ['listen.addIds', 'inCombat', 'DagannothCutscene.start', 'DagannothBossCutscene.start']

DEFINE = {'op': 'define', 'class': CLASS}


def talk():
    return [DEFINE, {'op': 'interact', 'type': NPC_TYPE, 'id': JOSSIK, 'option': 'talk-to', 'node': ['npc', 0]}]


def H(*bs):
    return [{'op': 'handle', 'b': b} for b in bs]


def C(n=1):
    return H(*[1] * n)


def case(name, actions, sweep=None, stage=5, attrs=None, combat=None, registered=True, **world):
    out = dict(name=name, actions=actions, npcs=[JOSSIK])
    out['questClasses'] = [QUEST] if registered else []
    out['questStages'] = {str(INDEX): stage}
    out['attrs'] = dict(attrs or {})
    if combat is not None:
        out['inCombat'] = combat
    out.update(world)
    return out, sweep


def cases():
    yield case('registration', [DEFINE], 0)
    yield case('registration twice', [DEFINE, DEFINE])
    yield case('talk before registration', [{'op': 'interact', 'type': NPC_TYPE, 'id': JOSSIK, 'option': 'talk-to',
                                               'node': ['npc', 0]}])
    # Stage 5, the baby alive: nine pages, then the cutscene.
    yield case('stage 5 story', talk() + C(11), 1)
    yield case('stage 5 story swept', talk() + C(11), 10)
    yield case('stage 5 story pages swept', talk() + C(4), 4)
    yield case('stage 5 closed', talk() + C(3) + [{'op': 'close'}] + C(2))
    yield case('stage 5 baby flag false', talk() + C(11), None, attrs={BABY: False})
    # Stage 5, the baby dead: four pages, then the boss cutscene.
    yield case('stage 5 mother', talk() + C(6), 1, attrs={BABY: True})
    yield case('stage 5 mother swept', talk() + C(6), 5, attrs={BABY: True})
    yield case('stage 5 mother unregistered quest', talk() + C(6), None, attrs={BABY: True}, registered=False)
    # After the quest.
    yield case('stage 100', talk() + C(6), 1, stage=100)
    yield case('stage 100 swept', talk() + C(6), 4, stage=100)
    yield case('stage 100 baby flag', talk() + C(6), None, stage=100, attrs={BABY: True})
    # Other stages: straight to the end.
    for stage in (0, 1, 4, 6, 99):
        yield case(f'stage {stage}', talk() + C(2), 1, stage=stage)
    # Busy: in combat or in the boss fight, at each stage the exec reads.
    for stage in (0, 5, 100):
        yield case(f'stage {stage} in combat', talk() + C(2), 1, stage=stage, combat=True)
        yield case(f'stage {stage} boss fight', talk() + C(2), 1, stage=stage, attrs={COMBAT: True})
        yield case(f'stage {stage} boss fight off', talk() + C(1), None, stage=stage, attrs={COMBAT: False},
                   combat=False)
    yield case('stage 5 both busy', talk() + C(1), 1, combat=True, attrs={COMBAT: True, BABY: True})
    yield case('stage 5 mother in combat', talk() + C(1), None, combat=True, attrs={BABY: True})
