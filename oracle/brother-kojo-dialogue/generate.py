"""Run the original BrotherKojoDialogue (content/region/kandarin/ardougne/dialogue/BrotherKojoDialogue.kt) on JDK 11 over the listener kit (oracle/content-kit/listener.py; a DialoguePlugin through its register and openId) with the quest
kit's overlay (oracle/quest-kit/stand-ins: the quest class registered through ClassScanner's QUEST branch) and the
Kandarin quest stand-ins (oracle/kandarin-quests-kit), and record what it does. Modelled on oracle/rasolo-dialogue.

The source is compiled unchanged on top of the dialogue kit build with the unchanged InteractionListener interface and
the listener kit's recording InteractionListeners. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/brother-kojo-dialogue-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kq = load('kandarin_quests_kit', ROOT / 'oracle/kandarin-quests-kit/kit.py')
kit = kq.load()
cases = load('brother_kojo_dialogue_cases', HERE / 'cases.py')

SOURCES = ['content/region/kandarin/ardougne/dialogue/BrotherKojoDialogue.kt', 'content/region/kandarin/ardougne/quest/clocktower/BrotherKojoDialogueFile.kt'] + kq.quest_sources(kq.CLOCK_TOWER)
SCOPE = cases.SCOPE

if __name__ == '__main__':
    kit.main('brother-kojo-dialogue', SOURCES, cases, SCOPE, __doc__, overlay=ROOT / 'oracle/quest-kit/stand-ins')
