"""Cases for larrissa-dialogue: what the original does, recorded by its generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, attrs, items, ...) plus the kit's (`shop`,
`settings`, ...) and the listener kit's (`scenery`: [id, x, y, z] per scenery node) and its `actions`: `define`
(class), `interact` (type, id, option, node), `use` (type, usedId, withId, used, with), `equip` (id, node, equip),
`dest` (type, id, option, node), and the dialogue kit's and dialogue-dsl's actions (oracle/content-kit/ListenerOps.java).
A node is ["npc", i], ["scenery", i], ["item", i] or ["player"]. `sweep` is the index of an action whose recorded calls
each fail once in turn, or None.
"""

CLASS = 'content.region.fremennik.lighthouse.dialogue.LarrissaDialogue'
QUEST = 'content.region.fremennik.lighthouse.quest.horror.HorrorFromTheDeep'
INDEX = 77  # HorrorFromTheDeep's index
NPC_TYPE = 2  # IntType.NPC ordinal
OUTSIDE, INSIDE = 1336, 1337
KEY, WEST, EAST, DOOR = 38, 36, 37, 39  # the quest's varbits

SCOPE = (
    'content/region/fremennik/lighthouse/dialogue/LarrissaDialogue.kt compiled unchanged on JDK 11 with Kotlin 1.8.20 '
    'and ConstLib 1.4.28 over the listener kit with the quest kit overlay (oracle/quest-kit/stand-ins, HorrorFromTheDeep '
    "registered through ClassScanner's QUEST branch, the quest's framework sources unchanged) and the Horror from the "
    "Deep stand-ins (oracle/horror-from-the-deep-kit: compile-only sendString and sendItemZoomOnInterface, which only the "
    "quest's finish reaches). The cases cover the registration (twice, and talking before it), talk-to on both NPCs at "
    'every stage the first exec reads (0, 1 with the key and each bridge half in every mix, 2 with the lighthouse door '
    'entered or not, 3, 4, 5, 100 and stages it names no label for), the stage-0 conversation down every option '
    '(passing through at each of the three menus, the quest started, each of the three menus after it and their '
    'answers), the stage changes to 2 and 3 (setQuestStage: the repository and the tab), closing mid-way and Continues '
    'past the end, with failure sweeps. Not packet bytes, real interfaces or definitions, or a live session.'
)

# Recorded call names the corpus must reach (the generator fails without them).
NEEDED_EVENTS = ['listen.addIds', 'ContentAPI.getVarbit', 'setVarbit']

DEFINE = {'op': 'define', 'class': CLASS}


def talk(npc=OUTSIDE):
    return [DEFINE, {'op': 'interact', 'type': NPC_TYPE, 'id': npc, 'option': 'talk-to', 'node': ['npc', 0]}]


def H(*bs):
    return [{'op': 'handle', 'b': b} for b in bs]


def C(n=1):
    return H(*[1] * n)


def case(name, actions, sweep=None, stage=0, varbits=None, npc=OUTSIDE, registered=True, **world):
    out = dict(name=name, actions=actions)
    out.setdefault('npcs', [npc])
    out['questClasses'] = [QUEST] if registered else []
    out['questStages'] = {str(INDEX): stage}
    out['varbits'] = {str(k): v for k, v in (varbits or {}).items()}
    out.update(world)
    return out, sweep


# Stage 0: "Hello there.", her plea, then [With what?, Sorry, just passing through].
S0 = talk() + C(2)
WITH_WHAT = S0 + H(2) + C(7)        # the six pages after "With what?": [But how can I help?, Sorry]
HOW = WITH_WHAT + H(2) + C(4)       # the three pages: [Okay, I'll help!, Sorry]
OKAY = HOW + H(2) + C(2)            # her thanks, the stage set, then [cousin, bridge, see what]


def cases():
    yield case('registration', [DEFINE], 0)
    yield case('defined twice', [DEFINE, DEFINE])
    yield case('before registration', talk()[1:])
    yield case('talk', talk(), 1)
    yield case('talk inside', talk(INSIDE), 1, npc=INSIDE)
    yield case('stage 0', S0 + C(1), len(S0))
    yield case('stage 0 passing through', S0 + H(3) + C(3), len(S0))
    yield case('stage 0 with what', WITH_WHAT, len(WITH_WHAT) - 1)
    yield case('stage 0 with what then passing', WITH_WHAT + H(3) + C(3), len(WITH_WHAT))
    yield case('stage 0 how', HOW, len(HOW) - 1)
    yield case('stage 0 how then passing', HOW + H(3) + C(3), len(HOW))
    yield case('stage 0 okay', OKAY, len(OKAY) - 2)
    yield case('stage 0 okay menu', OKAY + C(1), len(OKAY) - 1)
    yield case('stage 0 okay unregistered', OKAY, None, registered=False)
    for b in [2, 3, 4]:
        yield case(f'stage 0 menu {b}', OKAY + H(b) + C(6), len(OKAY))
    # From the cousin's answer: [bridge, see what]; from the bridge's: [cousin, see what].
    yield case('cousin then bridge', OKAY + H(2) + C(3) + H(2) + C(3) + H(2) + C(3) + H(3) + C(3), None)
    yield case('bridge then cousin', OKAY + H(3) + C(3) + H(2) + C(3) + H(3) + C(3), None)
    yield case('stage 0 closed', S0 + [{'op': 'close'}] + C(2), None)
    for key in [0, 1]:
        for west in [0, 1]:
            for east in [0, 1]:
                v = {KEY: key, WEST: west, EAST: east}
                complete = key and west and east
                yield case(f'stage 1 key {key} west {west} east {east}', talk() + C(4), 1 if complete else None,
                           stage=1, varbits=v)
    yield case('stage 1 complete through', talk() + C(4), 3, stage=1, varbits={KEY: 1, WEST: 1, EAST: 1})
    yield case('stage 1 key 2', talk() + C(3), None, stage=1, varbits={KEY: 2, WEST: 1, EAST: 1})
    for door in [0, 1]:
        yield case(f'stage 2 door {door}', talk(INSIDE) + C(3), 1 + 2 * door, stage=2, varbits={DOOR: door},
                   npc=INSIDE)
    for stage, n in [(3, 7), (4, 4), (5, 6), (100, 3)]:
        yield case(f'stage {stage}', talk() + C(n), 1, stage=stage)
    for stage in [6, 10, 99, 101, -1]:
        yield case(f'stage {stage}', talk() + C(1), None, stage=stage)
