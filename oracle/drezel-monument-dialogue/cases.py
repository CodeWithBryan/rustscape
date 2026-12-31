"""Cases for drezel-monument-dialogue: what the original DrezelMonumentDialogue does, recorded by
oracle/drezel-monument-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, inventory, attrs, talkedDrezel) plus the
quest kit's `questClasses` (PriestInPeril), `questDefinitions` (Nature Spirit by its constructor values) and
`questStages`. Actions: `register` (the dialogue), `openId` (Talk-to), `openArgs` (a null NPC), `handle` (Continue;
an option is its button).
"""

CLASS = 'content.region.misthalin.quest.priestinperil.DrezelMonumentDialogue'
QUEST = 'content.region.misthalin.quest.priestinperil.PriestInPeril'
# Nature Spirit's quest class, for the cases that walk NSDrezelDialogue to its start (the definition alone cannot start).
NATURE_QUEST = 'content.region.morytania.quest.naturespirit.NatureSpiritQuest'
NPC = 7707
INDEX = 99
NATURE = 95
PURE, PLAIN = 7936, 1436
RUNE = 'priest-in-peril:rune'

NEEDED_EVENTS = ['talkedDrezel', 'setTalkedDrezel', 'gameAttribute', 'gameSetAttribute', 'remove', 'username']

REGISTER = {'op': 'register', 'class': CLASS}
TALK = {'op': 'openId', 'key': NPC, 'npc': 0}
START = [REGISTER, TALK]


def H(b):
    return {'op': 'handle', 'b': b}


def O(n):
    return H(n + 1)


def C(n):
    return [H(1)] * n


def case(name, actions, sweep=None, stage=0, nature=0, registered=True, nature_registered=True, nature_class=False,
         **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', [NPC])
    out.setdefault('unstackable', [PLAIN, PURE, 2952, 2327, 2323])
    out['questClasses'] = ([QUEST] if registered else []) + ([NATURE_QUEST] if nature_class else [])
    out['questDefinitions'] = ([['NATURE_SPIRIT', NATURE, 94, 2, 307, 0, 1, 110]]
                               if nature_registered and not nature_class else [])
    out['questStages'] = {str(INDEX): stage, str(NATURE): nature}
    # Quest.finish's jingle draw, which the native host answers from the case (the oracle's draw is unseeded and
    # unrecorded).
    out['questRandom'] = [0]
    return out, sweep


def cases():
    # Stage 17: the damage explained (stage 18 at the end).
    yield case('stage 17', START, 1, stage=17)
    yield case('stage 17: told', START + C(16), 17, stage=17)
    yield case('stage 17: the end', START + C(17), None, stage=17)
    # Stage 18: how many more, with no essence.
    yield case('stage 18: none', START, 1, stage=18)
    yield case('stage 18: how many', START + C(1), 2, stage=18)
    yield case('stage 18: how many, stored', START + C(2), None, stage=18, attrs={RUNE: 12})
    # The essence counted: plain or pure, fewer, as many as or more than needed, against the stored count.
    for label, inventory, stored in [
        ('10 plain of 50', {str(PLAIN): 10}, None),
        ('10 pure of 50', {str(PURE): 10}, None),
        ('both, 5 plain, 7 pure', {str(PLAIN): 5, str(PURE): 7}, None),
        ('25 plain of 25', {str(PLAIN): 25}, 25),
        ('27 pure of 20', {str(PURE): 27}, 20),
        ('10 plain of 10', {str(PLAIN): 10}, 10),
        ('20 plain of 12', {str(PLAIN): 20}, 12),
        ('3 plain of 12', {str(PLAIN): 3}, 12),
        ('1 pure of 0', {str(PURE): 1}, 0),
    ]:
        attrs = {} if stored is None else {RUNE: stored}
        yield case(f'stage 18: {label}', START + C(2), 3, stage=18, inventory=inventory, attrs=attrs)
        yield case(f'stage 18: {label}, after', START + C(3), None, stage=18, inventory=inventory, attrs=attrs)
    # The last essence: the dagger and the quest finished.
    done = START + C(5)
    yield case('stage 18: finished', done, len(done) - 1, stage=18, inventory={str(PLAIN): 20}, attrs={RUNE: 20})
    yield case('stage 18: finished, no room', done, None, stage=18, inventory={str(PLAIN): 20}, attrs={RUNE: 20},
               room=0)
    # Stage 100: the warning, once.
    yield case('stage 100: the warning', START, 1, stage=100)
    warn = START + C(8)
    yield case('stage 100: warned', warn, len(warn) - 1, stage=100)
    # Warned: the Nature Spirit bands at or below 5.
    for nature in [0, 5]:
        talk = START + C(1)
        yield case(f'nature {nature}: options', talk, 2 if nature == 0 else None, stage=100, nature=nature,
                   talkedDrezel=True)
        yield case(f'nature {nature}: look around', talk + [O(1)] + C(2), None, stage=100, nature=nature,
                   talkedDrezel=True)
        yield case(f'nature {nature}: anything else', talk + [O(2)], 3 if nature == 0 else None, stage=100,
                   nature=nature, talkedDrezel=True)
        yield case(f'nature {nature}: no button', talk + [H(5)], None, stage=100, nature=nature,
                   talkedDrezel=True)
    # The greeting's second option to its end: NSDrezelDialogue opened and handled (its options), walked to the quest
    # started.
    into = START + C(1) + [O(2)] + C(2)
    yield case('nature 0: into NSDrezelDialogue', into, len(into) - 1, stage=100, talkedDrezel=True)
    accept = into + [O(2)] + C(2) + [O(4)] + C(2) + [O(1)] + C(5)
    yield case('nature 0: NSDrezelDialogue accepted', accept, None, stage=100, talkedDrezel=True, nature_class=True)
    # Nature Spirit's stages 6 to 99: NSDrezelDialogue opened from the open.
    for nature in [6, 15, 35, 40, 99]:
        yield case(f'nature {nature}: NSDrezelDialogue', START + C(5), 1 if nature in (6, 35) else None, stage=100,
                   nature=nature, talkedDrezel=True)
    yield case('nature 100', START, 1, stage=100, nature=100, talkedDrezel=True)
    yield case('nature 100: the end', START + C(1), None, stage=100, nature=100, talkedDrezel=True)
    yield case('stage 0: nature 0', START, None, stage=0)
    yield case('stage 18: nature unregistered', START, None, stage=10, nature_registered=False)
    yield case('the quest unregistered', START, 1, registered=False)
    yield case('no npc', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': [None]}], None, stage=17)
