"""Cases for warrior-dialogue: what the original WarriorDialogue does, recorded by oracle/warrior-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, levels) plus the quest kit's `questDefinitions`
(Lost City by its constructor values: the dialogue reaches no member LostCity overrides) and `questStages`. Actions:
`register` (the dialogue), `openId` (Talk-to), `handle` (Continue; a topic or an option is its button).
"""

CLASS = 'content.region.misthalin.lumbridge.quest.lostcity.WarriorDialogue'
LOST_CITY = ['LOST_CITY', 83, 82, 3, 147, 0, 1, 6]
INDEX = 83
NPC = 650
CRAFTING, WOODCUTTING = 12, 8

NEEDED_EVENTS = ['setVarp', 'dialoguePlayer']

REGISTER = {'op': 'register', 'class': CLASS}
TALK = {'op': 'openId', 'key': NPC, 'npc': 0}
START = [REGISTER, TALK]


def H(b):
    return {'op': 'handle', 'b': b}


def O(n):
    """Topic or option n: its button n + 1 (the first line is the title)."""
    return H(n + 1)


def C(n):
    return [H(1)] * n


def case(name, actions, sweep=None, stage=0, registered=True, levels=None, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', [NPC])
    out['questDefinitions'] = [LOST_CITY] if registered else []
    out['questStages'] = {str(INDEX): stage}
    if levels is not None:
        out['levels'] = {str(k): v for k, v in levels.items()}
    return out, sweep


ABLE = {CRAFTING: 31, WOODCUTTING: 36}


def cases():
    last = lambda actions: len(actions) - 1
    # Stage 0: the greeting and the first topics.
    yield case('stage 0: hello', START, 1)
    topics = START + C(1)
    yield case('stage 0: topics', topics, last(topics))
    # What are you camped out here for? (100) -> Zanaris topics (3).
    camped = topics + [O(1)] + C(2)
    yield case('camped: to the Zanaris topics', camped, last(camped))
    # Who's Zanaris? (301) -> the hidden topics (4) -> how (400) -> the options (5).
    who = camped + [O(1)] + C(2)
    yield case("who's zanaris", who, last(who))
    how = who + [O(1)] + C(2)
    yield case('how: the options', how, last(how))
    # Option 1: please tell me (200..204).
    please = how + [O(1)] + C(6)
    yield case('options: please tell me', please, last(please))
    yield case('options: please tell me, past the end', please + C(2), None)
    # Option 2: you don't know either (501, 502) -> the leprechaun (600) -> thanks (700) -> the start (8).
    either = how + [O(2)] + C(6)
    yield case('options: you do not know either', either, last(either))
    start = either + C(1)
    # Quest.hasRequirements is the base's (true, LostCity does not override it): the levels are not read.
    yield case('the start', start, last(start))
    yield case('the start, Crafting and Woodcutting met', start, None, levels=ABLE)
    yield case('the start, then talk again', start + [TALK, H(1)], None, levels=ABLE)
    yield case('the start, unregistered', start, last(start), registered=False)
    yield case('options: no button', how + [H(5)], None)
    # What's Zanaris? (302) -> the options directly.
    what = camped + [O(2)] + C(2)
    yield case("what's zanaris", what, last(what))
    # What makes you think it's out here? (300) -> the hidden topics; no such thing (450) -> back to the Zanaris topics.
    think = camped + [O(3)] + C(2)
    yield case('what makes you think', think, last(think))
    nothing = think + [O(2)] + C(2)
    yield case("there's no such thing", nothing, last(nothing))
    # Do you know any good adventures? (101) -> topics (2): please tell me (200) or not a good adventure (250..252).
    adventures = topics + [O(2)] + C(2)
    yield case('adventures', adventures, last(adventures))
    tell = adventures + [O(1)] + C(6)
    yield case('adventures: please tell me', tell, last(tell))
    found = adventures + [O(2)] + C(5)
    yield case('adventures: not a good adventure', found, last(found))
    # The other stages.
    for stage, presses in [(10, 2), (20, 3), (21, 3), (100, 4), (5, 1), (50, 1), (99, 1), (101, 1)]:
        path = START + C(presses)
        yield case(f'stage {stage}', path, 1 if stage in (10, 20, 21, 100) else None, stage=stage)
        yield case(f'stage {stage}: past the end', path + C(1), None, stage=stage)
    yield case('the quest unregistered', START + C(1), 1, registered=False)
