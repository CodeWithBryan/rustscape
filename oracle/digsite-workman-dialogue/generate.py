"""Run the original DigsiteWorkmanDialogue (content/region/misthalin/digsite/quest/thedigsite/DigsiteWorkmanDialogue.kt) on JDK 11 over the dialogue content kit
(oracle/content-kit/dialogue.py) with the Dig Site's overlay (oracle/dig-site/stand-ins) and record what it does.
Laid out by tools/content_scaffold.py.

The source is compiled unchanged on top of the dialogue-dsl build (its unchanged classes, inserted original text and
recording stand-ins) with the kit's stand-ins. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/digsite-workman-dialogue-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


# The class is also an InteractionListener: the listener kit (the dialogue kit with the unchanged InteractionListener)
# compiles it; the cases call only dialogue actions.
kit = load('content_kit_listener', ROOT / 'oracle/content-kit/listener.py')
cases = load('digsite_workman_dialogue_cases', HERE / 'cases.py')

# As oracle/priest-in-peril-use-listener: the quest kit overlay already opens components and has anyInEquipment.
kit.PATCHES = [p for p in kit.PATCHES if p[0] != 'core/game/node/entity/player/link/InterfaceManager.java']
_kit_patch = kit.patch


def _patch(name, text):
    text = _kit_patch(name, text)
    if name == 'core/api/ContentAPI.kt':
        # the original text the marker inserted: the member up to its closing brace
        at = text.find('\nfun anyInEquipment(player: Player, vararg ids: Int): Boolean {\n')
        if at >= 0:
            text = text[:at + 1] + text[text.index('\n}\n', at) + 3:]
    return text


kit.patch = _patch

# The port's own class first (tools/test_content_scaffold.py reads its area from it), then the quest class and the
# framework sources replacing the dialogue-dsl stand-ins.
SOURCES = [
    'content/region/misthalin/digsite/quest/thedigsite/DigsiteWorkmanDialogue.kt',
    'content/region/misthalin/digsite/quest/thedigsite/TheDigSite.kt',
    'content/data/Quests.kt',
    'core/game/node/entity/player/link/quest/Quest.java',
    'core/game/node/entity/player/link/quest/QuestRepository.java',
    'core/game/requirement/Requirement.kt',
]
SCOPE = (
    'content/region/misthalin/digsite/quest/thedigsite/DigsiteWorkmanDialogue.kt compiled unchanged on '
    "JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28 over the listener kit (the dialogue content kit with the unchanged InteractionListener) with the Dig Site's "
    "overlay (oracle/dig-site/stand-ins: the quest kit's overlay, a Player whose QuestRepository is the "
    "original, with PacketDispatch's sendModelOnInterface; TheDigSite registered through ClassScanner's "
    'QUEST branch): the dialogue-dsl build (its unchanged dialogue core and DSLs, inserted original text '
    "and recording stand-ins) with the kit stand-ins. Registration is ClassScanner's DIALOGUE branch (the "
    'no-argument constructor, init()); talking is DialogueInterpreter.open(id, npc). The cases walk every '
    'stage and topic, the three workmen, an unlisted button, and opened with no NPC. Not packet bytes, '
    'real interfaces or definitions, or a live session.'
)

if __name__ == '__main__':
    kit.main('digsite-workman-dialogue', SOURCES, cases, SCOPE, __doc__, overlay=ROOT / 'oracle/dig-site/stand-ins')
