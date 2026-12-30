"""Run the original Tree Gnome Village dialogue files (content/region/kandarin/quest/tree: Ballista, CommanderMontai, Elkoy, KhazardWarlord, KingBolren, LieutenantSchepbur, LocalGnome, Remsai, TrackerGnomeOne/Two/Three) on JDK 11 over the listener kit (oracle/content-kit/listener.py) with the quest
kit's overlay (oracle/quest-kit/stand-ins: the quest class registered through ClassScanner's QUEST branch) and the
Kandarin quest stand-ins (oracle/kandarin-quests-kit), and record what it does. Files a live-only listener (TreeGnomeVillageListeners) opens: the cases open it with the listener kit's openFile.

The sources are compiled unchanged on top of the dialogue kit build with the unchanged InteractionListener interface and
the listener kit's recording InteractionListeners. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/tree-gnome-village-dialogues-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kq = load('kandarin_quests_kit', ROOT / 'oracle/kandarin-quests-kit/kit.py')
kit = kq.load()
cases = load('tree_gnome_village_dialogues_cases', HERE / 'cases.py')

SOURCES = [f'content/region/kandarin/quest/tree/{n}.kt' for n in cases.FILES] + kq.quest_sources(kq.TREE_GNOME_VILLAGE)
SCOPE = cases.SCOPE

if __name__ == '__main__':
    kit.main('tree-gnome-village-dialogues', SOURCES, cases, SCOPE, __doc__, overlay=ROOT / 'oracle/quest-kit/stand-ins')
