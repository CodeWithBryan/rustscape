"""Run the original TrufitusHandler (content/region/karamja/handlers/TrufitusHandler.kt) with the Trufitus dialogue it
opens (content/region/karamja/quest/junglepotion/TrufitusJPDialogue.kt) and JunglePotionListeners' companion `giveHerb`
on JDK 11 over the listener kit (oracle/content-kit/listener.py) with the quest kit's overlay (oracle/quest-kit/stand-ins:
JunglePotion registered through ClassScanner's QUEST branch), and the Jungle Potion kit
(oracle/jungle-potion-kit, over oracle/kandarin-quests-kit), and record what it does. Laid out by tools/listener_scaffold.py.

The source is compiled unchanged on top of the dialogue kit build with the unchanged InteractionListener interface and
the listener kit's recording InteractionListeners. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/trufitus-handler-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


jp = load('jungle_potion_kit', ROOT / 'oracle/jungle-potion-kit/kit.py')
kit = jp.load()
cases = load('trufitus_handler_cases', HERE / 'cases.py')

SOURCES = ['content/region/karamja/handlers/TrufitusHandler.kt',
           'content/region/karamja/quest/junglepotion/TrufitusJPDialogue.kt',
           'content/region/karamja/quest/junglepotion/JunglePotionListeners.kt'] + jp.quest_sources(jp.JUNGLE_POTION)
SCOPE = cases.SCOPE

if __name__ == '__main__':
    kit.main('trufitus-handler', SOURCES, cases, SCOPE, __doc__, overlay=ROOT / 'oracle/quest-kit/stand-ins')
