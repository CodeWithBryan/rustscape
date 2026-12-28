"""Cases for miss-schism-dialogue: what the original MissSchismDialogue does, recorded by
oracle/miss-schism-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs) plus the quest kit's `questClasses`
(VampireSlayer, registered through ClassScanner's QUEST branch) and `questStages`. Actions: `register` (the
dialogue), `openId` (Talk-to), `openArgs` (a null NPC), `handle` (Continue; an option is its button). `sweep` is the
index of an action whose recorded calls each fail once in turn, or None.
"""

CLASS = 'content.region.misthalin.draynor.dialogue.MissSchismDialogue'
QUEST = 'content.region.misthalin.draynor.quest.vampire.VampireSlayer'
NPC = 2634
INDEX = 30            # VampireSlayer's index

NEEDED_EVENTS = []

REGISTER = {'op': 'register', 'class': CLASS}
TALK = {'op': 'openId', 'key': NPC, 'npc': 0}


def H(b=1):
    return {'op': 'handle', 'b': b}


def O(n):
    """Option n of an options interface: its button n + 1 (the interpreter passes buttonId - 1)."""
    return H(n + 1)


def C(n):
    """n Continues."""
    return [H(1)] * n


def case(name, actions, sweep=None, stage=0, registered=True):
    out = dict(name=name, actions=actions, npcs=[NPC])
    out['questClasses'] = [QUEST] if registered else []
    out['questStages'] = {str(INDEX): stage}
    return out, sweep


def walk(label, prefix, length, stage, registered=True):
    """Every step of a branch from the end of `prefix`, `length` Continues on, then one more."""
    for n in range(length + 2):
        acts = prefix + C(n)
        yield case(f'{label} +{n}', acts, len(acts) - 1 if n <= length else None, stage, registered)


def cases():
    start = [REGISTER, TALK]
    yield case('the news', start, 1)
    yield case('the options', start + C(1), 2)
    opts = start + C(1)
    for stage, label in [(0, 'not started'), (10, 'started'), (100, 'complete')]:
        # The news: the vampire (the completion check at 110) and the bank.
        news = opts + [O(1)]
        yield case(f'{label}: news', news, len(news) - 1, stage)
        vampire = news + C(2) + [O(1)]
        yield case(f'{label}: news, the choice', news + C(2), len(news) + 1, stage)
        yield from walk(f'{label}: the vampire', vampire, 5 if stage == 100 else 3, stage)
        if stage == 0:
            yield from walk(f'{label}: the bank', news + C(2) + [O(2)], 6, stage)
            yield case(f'{label}: news, an unknown button', news + C(2) + [H(9)], len(news) + 2, stage)
        # Who are you (the completion check at 23).
        yield from walk(f'{label}: who', opts + [O(2)], 6 if stage == 100 else 4, stage)
    yield from walk('the horrible woman', opts + [O(3)], 2, 0)
    yield case('an unknown button', opts + [H(9)], 2)
    yield case('an unknown button, then', opts + [H(9), H()], None)
    yield from walk('unregistered: the vampire', opts + [O(1)] + C(2) + [O(1)], 3, 0, registered=False)
    yield from walk('unregistered: who', opts + [O(2)], 4, 0, registered=False)
    yield case('null npc', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': [None]}], 1)
    yield case('null npc: Continue', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': [None]}, H()], None)
