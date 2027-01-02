"""Cases for tears-of-guthix-listeners: what the original TearsOfGuthixListeners does, recorded by its generate.py.

The cases and their format are oracle/tears-of-guthix-files/cases.py's (`listener_cases()` there, shared with Juna's
dialogue corpus); this module only selects them.
"""
import importlib.util
import pathlib

_spec = importlib.util.spec_from_file_location(
    'tears_of_guthix_files_cases_shared',
    pathlib.Path(__file__).resolve().parents[1] / 'tears-of-guthix-files' / 'cases.py')
_files = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(_files)

SCOPE = _files.LISTENER_SCOPE
NEEDED_EVENTS = _files.LISTENER_NEEDED_EVENTS


def cases():
    yield from _files.listener_cases()
