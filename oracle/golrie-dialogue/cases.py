"""Cases for golrie-dialogue: what the original GolrieDialogue (and the GolrieDialogueFile it opens) does, recorded by
its generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, `inventory`, ...) plus the quest kit's
`questClasses` (WaterfallQuest) and its `actions`: `define` (class), `interact` (type, id, option, node), the listener
kit's `openFile` (the file built by reflection from its class and arguments, opened as WaterfallListeners' gate and the
file's own scripts open it: DialogueLabeller.open), the dialogue kit's `handle` (Continue) and `close`. `sweep` is the
index of an action whose recorded calls each fail once in turn, or None.
"""

CLASS = 'content.region.kandarin.quest.waterfall.GolrieDialogue'
FILE = 'content.region.kandarin.quest.waterfall.GolrieDialogueFile'
QUEST = 'content.region.kandarin.quest.waterfall.WaterfallQuest'
INDEX = 65
NPC_TYPE = 2  # IntType.NPC ordinal
GOLRIE = 306
KEY, PEBBLE = 293, 294

SCOPE = (
    'content/region/kandarin/quest/waterfall/GolrieDialogue.kt compiled unchanged on JDK 11 with Kotlin 1.8.20 and '
    'ConstLib 1.4.28 over the listener kit with the quest kit overlay (oracle/quest-kit/stand-ins, WaterfallQuest '
    "registered through ClassScanner's QUEST branch) and the Kandarin quest kit (oracle/kandarin-quests-kit). The "
    'cases cover the registration (twice, and talking before it), talk-to (the "init" label: the junk, its '
    'afterClose queueing the search script), the file opened at each other label as the gate and the scripts open '
    'it ("got_pebble": the pebble added or dropped, the key taken or not, the thanks queued; "thanks"; '
    '"door_no_business_here"; "door_on_quest" with and without the key; an unknown label), closing before and after '
    'each afterClose stage and Continues past the end, with failure sweeps. The queued scripts are recorded, not run '
    '(their bodies are the live binding\'s). Not packet bytes, real interfaces or definitions, or a live session.'
)

# Recorded call names the corpus must reach (the generator fails without them).
NEEDED_EVENTS = ['listen.add', 'queueScript', 'ContentAPI.removeItem', 'ContentAPI.inInventory']

DEFINE = {'op': 'define', 'class': CLASS}
TALK = [DEFINE, {'op': 'interact', 'type': NPC_TYPE, 'id': GOLRIE, 'option': 'talk-to', 'node': ['npc', 0]}]


def OPEN(label):
    return [{'op': 'openFile', 'class': FILE, 'args': [label], 'labeller': True, 'npc': 0}]


def H(*bs):
    return [{'op': 'handle', 'b': b} for b in bs]


def C(n=1):
    return H(*[1] * n)


def case(name, actions, sweep=None, stage=30, **world):
    out = dict(name=name, actions=actions)
    out.setdefault('npcs', [GOLRIE])
    out.setdefault('unstackable', [KEY, PEBBLE])
    out.setdefault('stackable', [])
    out['questClasses'] = [QUEST]
    out['questStages'] = {str(INDEX): stage}
    out.update(world)
    return out, sweep


def walk(name, start, depth, **world):
    for n in range(depth + 1):
        yield case(f'{name} {n}', start + C(n), len(start) + n - 1 if n else len(start) - 1, **world)


def cases():
    yield case('registration', [DEFINE], 0)
    yield case('defined twice', [DEFINE, DEFINE])
    yield case('before registration', TALK[1:])
    yield from walk('init', TALK, 4)
    for k in range(4):
        yield case(f'init closed after {k}', TALK + C(k) + [{'op': 'close'}], len(TALK) + k)
    yield case('init opened as null', OPEN(None) + C(4), None)
    yield from walk('got pebble', OPEN('got_pebble'), 2)
    yield from walk('got pebble with the key', OPEN('got_pebble'), 2, inventory={str(KEY): 1})
    yield case('got pebble, full', OPEN('got_pebble') + C(2), 2, inventory={str(KEY): 1}, freeSlots=0)
    for k in range(3):
        yield case(f'got pebble closed after {k}', OPEN('got_pebble') + C(k) + [{'op': 'close'}], len(OPEN('')) + k,
                   inventory={str(KEY): 1})
    yield from walk('thanks', OPEN('thanks'), 2)
    yield from walk('no business', OPEN('door_no_business_here'), 1, stage=10)
    yield from walk('on quest without the key', OPEN('door_on_quest'), 3)
    yield from walk('on quest with the key', OPEN('door_on_quest'), 5, inventory={str(KEY): 1})
    yield case('on quest with two keys', OPEN('door_on_quest') + C(5), None, inventory={str(KEY): 2})
    yield case('an unknown label', OPEN('nowhere') + C(1), None)
