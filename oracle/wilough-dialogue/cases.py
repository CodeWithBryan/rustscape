"""Cases for wilough-dialogue: what the original WiloughDialogue does, recorded by oracle/wilough-dialogue/generate.py.
They are oracle/shilop-dialogue/cases.py's `lad_cases` (WiloughDialogue is a copy of ShilopDialogue): see that file.
"""
import importlib.util
import pathlib

_spec = importlib.util.spec_from_file_location(
    'shilop_dialogue_cases', pathlib.Path(__file__).resolve().parents[1] / 'shilop-dialogue/cases.py')
_shilop = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(_shilop)

CLASS = 'content.region.misthalin.varrock.dialogue.WiloughDialogue'
NPC = 783
BROTHER = 781
NEEDED_EVENTS = _shilop.NEEDED_EVENTS


def cases():
    yield from _shilop.lad_cases(CLASS, NPC, BROTHER)
