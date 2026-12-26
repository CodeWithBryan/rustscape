"""Cases for shilop-dialogue: what the original ShilopDialogue does, recorded by oracle/shilop-dialogue/generate.py.
oracle/wilough-dialogue/cases.py runs the same cases on WiloughDialogue through `lad_cases`.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, inventory) plus the quest kit's
`questDefinitions` (GERTRUDES_CAT from its constructor values, a base-only quest) and `questStages`. Actions:
`register` (the dialogue), `openId` (Talk-to: `id` from the NPC), `openArgs` (an Integer id, null, or none),
`handle` (Continue; an option is its button).
"""

CLASS = 'content.region.misthalin.varrock.dialogue.ShilopDialogue'
NPC = 781
BROTHER = 783
INDEX = 67            # GertrudesCat's index
DEFINITION = ['GERTRUDES_CAT', 67, 66, 1, 180, 0, 1, 100]
COINS = 995

# Recorded call names the corpus must reach (the generator fails without them).
NEEDED_EVENTS = ['containsItem', 'remove', 'itemOn']


def H(b=1):
    return {'op': 'handle', 'b': b}


def O(n):
    """Option n of an options interface: its button n + 1 (the interpreter passes buttonId - 1)."""
    return H(n + 1)


def C(n):
    return [H(1)] * n


def lad_cases(klass, npc, brother):
    register = {'op': 'register', 'class': klass}

    def case(name, actions, sweep=None, stage=0, registered=True, **world):
        out = dict(name=name, actions=actions)
        out.update(world)
        out.setdefault('npcs', [npc, brother])
        out.setdefault('stackable', [COINS])
        out['questDefinitions'] = [DEFINITION] if registered else []
        out['questStages'] = {str(INDEX): stage}
        return out, sweep

    talk = [register, {'op': 'openId', 'key': npc, 'npc': 0}]
    # Stage 0 (and any stage without a branch): the brag, to its end.
    yield case('not started: greeting', talk, 1)
    yield case('not started: the brag', talk + C(6), 2)
    yield case('not started: after', talk + C(7), None)
    yield case('stage 100: the brag', talk + C(3), None, stage=100)
    yield case('the quest unregistered', talk + [H()], 1, registered=False)
    # Stage 10: the price, declined or paid.
    offer = talk + C(15)
    yield case('stage 10: the story', talk + C(14), 1, stage=10)
    yield case('stage 10: the options', offer, len(offer) - 1, stage=10)
    yield case('stage 10: declined', offer + [O(1), H(), H()], len(offer), stage=10)
    pay = offer + [O(2)]
    yield case('stage 10: paid, no coins', pay + [H()], len(pay), stage=10, inventory={str(COINS): 99})
    yield case('stage 10: paid, no coins, after', pay + C(2), None, stage=10, inventory={str(COINS): 99})
    yield case('stage 10: paid', pay + [H()], len(pay), stage=10, inventory={str(COINS): 150})
    yield case('stage 10: paid, the directions', pay + C(6), len(pay) + 2, stage=10, inventory={str(COINS): 100})
    # setStage(20) leaves no recorded call: talking again reads it back (stage 20's question).
    yield case('stage 10: paid, talked to again', pay + C(6) + talk[1:] + [H()], None, stage=10,
               inventory={str(COINS): 100})
    yield case('stage 10: no coins, talked to again', pay + C(2) + talk[1:], None, stage=10,
               inventory={str(COINS): 99})
    # Stages 20 to 50: where Fluffs was seen.
    for stage in (20, 30, 40, 50):
        yield case(f'stage {stage}', talk + C(2), 1 if stage == 20 else None, stage=stage)
    # The id from open's argument: the other brother's id, an Integer, null, or no argument.
    yield case('opened on the brother', [register, {'op': 'openId', 'key': npc, 'npc': 1}] + C(15), None, stage=10)
    for name, args in [('an Integer', [brother]), ('another Integer', [npc]), ('null', [None]), ('nothing', [])]:
        yield case(f'opened with {name}', [register, {'op': 'openArgs', 'key': npc, 'args': args}] + C(15) + [O(2), H()],
                   None, stage=10, inventory={str(COINS): 100})


def cases():
    yield from lad_cases(CLASS, NPC, BROTHER)
