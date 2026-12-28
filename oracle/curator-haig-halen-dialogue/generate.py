"""Run the original CuratorHaigHalenDialogue (content/region/misthalin/varrock/quest/shieldofarrav/CuratorHaigHalenDialogue.kt) on JDK 11 over the dialogue content kit
(oracle/content-kit/dialogue.py) with the Dig Site's overlay (oracle/dig-site/stand-ins) and record what it does.
Laid out by tools/content_scaffold.py.

The source is compiled unchanged on top of the dialogue-dsl build (its unchanged classes, inserted original text and
recording stand-ins) with the kit's stand-ins. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/curator-haig-halen-dialogue-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('curator_haig_halen_dialogue_cases', HERE / 'cases.py')

# The port's own class first (tools/test_content_scaffold.py reads its area from it), then the quest class and the
# framework sources replacing the dialogue-dsl stand-ins.
SOURCES = [
    'content/region/misthalin/varrock/quest/shieldofarrav/CuratorHaigHalenDialogue.kt',
    'content/region/misthalin/digsite/quest/thedigsite/TheDigSite.kt',
    'content/data/Quests.kt',
    'core/game/node/entity/player/link/quest/Quest.java',
    'core/game/node/entity/player/link/quest/QuestRepository.java',
    'core/game/requirement/Requirement.kt',
]
SCOPE = (
    'content/region/misthalin/varrock/quest/shieldofarrav/CuratorHaigHalenDialogue.kt compiled unchanged '
    "on JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28 over the dialogue content kit with the Dig Site's "
    "overlay (oracle/dig-site/stand-ins: the quest kit's overlay, a Player whose QuestRepository is the "
    "original, with PacketDispatch's sendModelOnInterface; TheDigSite registered through ClassScanner's "
    'QUEST branch): the dialogue-dsl build (its unchanged dialogue core and DSLs, inserted original text '
    "and recording stand-ins) with the kit stand-ins. Registration is ClassScanner's DIALOGUE branch (the "
    'no-argument constructor, init()); talking is DialogueInterpreter.open(id, npc). The overlay adds '
    "DiaryType.VARROCK and AchievementDiaryManager.hasCompletedTask (copied from the estate agent's); the kit has "
    'inert stand-ins for CuratorHaigHalenSOADialogue and CuratorHaigHalenGolemDialogue (handling either '
    'fails; no case selects their topics). Shield of Arrav is a base-only quest by its constructor values '
    '(questDefinitions) where a case gives its stage. The cases walk the greeting (with and without 50 '
    'quest points, the diary task done or not), both small-talk topics, the Dig Site letter at stage 1 '
    '(held: stamped, the removal refused; not held), stage 2 (the sealed letter lost: replaced; held), '
    'the Shield of Arrav and The Golem topics shown, unlisted buttons, Continues past the ends and '
    'failure sweeps. Not packet bytes, real interfaces or definitions, or a live session.'
)

if __name__ == '__main__':
    kit.main('curator-haig-halen-dialogue', SOURCES, cases, SCOPE, __doc__, overlay=ROOT / 'oracle/dig-site/stand-ins')
