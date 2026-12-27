"""Cases for gertrudes-cat-dialogue: what the original GertrudesCatDialogue does, recorded by
oracle/gertrudes-cat-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs) plus the quest kit's `questDefinitions`
(GERTRUDES_CAT from its constructor values, a base-only quest) and `questStages`. Actions: `register` (the dialogue),
`openId` (Talk-to Fluffs), `openArgs`, `handle` (an option is its button) and `pulse` (one pulse() of the i-th pulse
kept: the PulseManager's and the Pulser's, in order).
"""

CLASS = 'content.region.misthalin.varrock.dialogue.GertrudesCatDialogue'
NPC = 2997
INDEX = 67            # GertrudesCat's index
DEFINITION = ['GERTRUDES_CAT', 67, 66, 1, 180, 0, 1, 100]

NEEDED_EVENTS = ['pulseRun', 'submitPulse', 'sendChat', 'animate']

REGISTER = {'op': 'register', 'class': CLASS}
TALK = {'op': 'openId', 'key': NPC, 'npc': 0}


def H(b=1):
    return {'op': 'handle', 'b': b}


def O(n):
    """Option n of an options interface: its button n + 1 (the interpreter passes buttonId - 1)."""
    return H(n + 1)


def P(i=0, n=1):
    return [{'op': 'pulse', 'i': i}] * n


def case(name, actions, sweep=None, stage=20, registered=True, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', [NPC])
    out['questDefinitions'] = [DEFINITION] if registered else []
    out['questStages'] = {str(INDEX): stage}
    return out, sweep


def cases():
    start = [REGISTER, TALK]
    yield case('the options', start, 1)
    # Talk-with: a miaow before 60, the line from 60.
    for stage in (10, 50, 60, 100):
        yield case(f'stage {stage}: talk-with', start + [O(1)], 2, stage=stage)
    yield case('stage 60: talk-with, after', start + [O(1), H()], None, stage=60)
    # Pick-up: the pulse to its end (5 pulses) at each stage, then the line's end.
    for stage in (10, 20, 30, 40, 50, 60):
        pick = start + [O(2)]
        yield case(f'stage {stage}: pick-up', pick, 2, stage=stage)
        yield case(f'stage {stage}: pick-up, the pulse', pick + P(0, 5), len(pick) + 4, stage=stage)
        yield case(f'stage {stage}: pick-up, past the end', pick + P(0, 6) + [H()], None, stage=stage)
    yield case('stage 20: pick-up, the bend swept', start + [O(2)] + P(0, 1), len(start) + 1, stage=20)
    yield case('stage 20: pick-up, the hiss swept', start + [O(2)] + P(0, 3), len(start) + 3, stage=20)
    # Stroke: its pulse, and (but at 40) the 7-tick pulse that ends the dialogue.
    for stage in (20, 30, 40, 50, 100):
        stroke = start + [O(3)]
        yield case(f'stage {stage}: stroke', stroke, 2, stage=stage)
        yield case(f'stage {stage}: stroke, the pulse', stroke + P(0, 5), len(stroke) + 4, stage=stage)
        yield case(f'stage {stage}: stroke, the end pulse', stroke + P(0, 5) + P(1), len(stroke) + 5, stage=stage)
        yield case(f'stage {stage}: stroke, the end pulse first', stroke + P(1) + P(0, 5) + [H()], None, stage=stage)
    # The 545 button at stage 0 and the 545 stage (after the pulse's line).
    yield case('button 545', start + [H(546)], 2)
    yield case('the 545 stage', start + [O(2)] + P(0, 5) + [H()], None, stage=30)
    yield case('an unknown option', start + [H(5), H()], None)
    # The quest unregistered (getStage on null), and open on a non-NPC.
    yield case('the quest unregistered: talk-with', start + [O(1)], None, registered=False)
    yield case('the quest unregistered: pick-up', start + [O(2)] + P(0, 5), None, registered=False)
    yield case('open with an Integer', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': [NPC]}, O(1)], None)
    yield case('open with null', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': [None]}, O(1)], None)
