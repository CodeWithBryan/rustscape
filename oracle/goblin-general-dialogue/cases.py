"""Cases for goblin-general-dialogue: what the original GDiplomacyCutscene.GoblinGeneralDialogue does at The Lost
Tribe's stage 43 and after Goblin Diplomacy, recorded by oracle/goblin-general-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs: the two generals, `draws` for
RandomFunction.random, varps) plus the quest kit's `questClasses` (LostTribe), `questDefinitions` (Goblin Diplomacy,
base-only by its constructor values) and `questStages`. Actions: `register`, `openId` (Talk-to), `handle`
(Continue; an option is its button). Goblin Diplomacy's own branches (its stages 0 to 30: the arguments, the armour
and the cutscene) are not in the corpus: the port refuses them (docs/lost-tribe.md).
"""

CLASS = 'content.region.asgarnia.goblinvillage.quest.goblindiplomacy.GDiplomacyCutscene$GoblinGeneralDialogue'
TRIBE_CLASS = 'content.region.misthalin.dorgeshuun.quest.thelosttribe.LostTribe'
GD = ['GOBLIN_DIPLOMACY', 20, 19, 5]
WARTFACE, BENTNOZE = 4494, 4493
TRIBE, GDI = 84, 20

NEEDED_EVENTS = ['findNpc', 'emoteUnlock', 'setVarbit', 'setAttribute', 'ContentAPI.getVarp', 'RANDOM.nextInt']

REGISTER = {'op': 'register', 'class': CLASS}


def H(b):
    return {'op': 'handle', 'b': b}


def O(n):
    """The option n (from 0): button n + 2 on an options interface."""
    return H(n + 2)


def talk(npc=0):
    return [REGISTER, {'op': 'openId', 'key': [WARTFACE, BENTNOZE][npc], 'npc': npc}]


def case(name, actions, sweep=None, tlt=43, gd=100, npcs=(WARTFACE, BENTNOZE), registered=True, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out['npcs'] = list(npcs)
    out['questClasses'] = [TRIBE_CLASS]
    out['questDefinitions'] = [GD] if registered else []
    out['questStages'] = {str(TRIBE): tlt, str(GDI): gd}
    out.setdefault('draws', [2])
    out.setdefault('varps', {})
    out.setdefault('varbits', {})
    return out, sweep


def walk(name, start, depth, sweep_at=None, **world):
    for n in range(depth + 2):
        sweep = len(start) + n - 1 if n == sweep_at else None
        yield case(f'{name}: {n} continues', start + [H(1)] * n, sweep, **world)


def cases():
    # The Lost Tribe at 43: the Dorgeshuun, the three answers, the emotes and stage 44.
    yield from walk('43: wartface', talk(0), 4, 0)
    yield from walk('43: bentnoze', talk(1), 4, 3)
    menu = talk(0) + [H(1)] * 5
    yield from walk('43: make up your minds', menu + [O(0)], 4, 3)
    yield from walk('43: decide for you', menu + [O(1)], 3, 2)
    story = menu + [O(2)]
    yield from walk('43: what happened', story, 30, 25)
    yield case('43: an unlisted button', menu + [O(3), H(1)], None)
    yield case('43: one general only', talk(0) + [H(1), H(1)], 2, npcs=(WARTFACE,))
    yield case('43: goblin diplomacy at 30', talk(0) + [H(1)], 1, gd=30)
    yield case('43: goblin diplomacy unregistered', talk(0) + [H(1)], None, registered=False)
    yield case('43: grubfoot varp 4', talk(0), 0, varps={'62': 4})
    yield case('43: grubfoot varp 6', talk(0), None, varps={'62': 6})
    # Goblin Diplomacy complete, the Lost Tribe at other stages.
    for tlt in (0, 42, 44, 100):
        yield from walk(f'goblin diplomacy done, tribe {tlt}', talk(0), 2, 1 if tlt == 0 else None, tlt=tlt)
    yield from walk('goblin diplomacy done: bentnoze', talk(1), 2, None, tlt=44)
    yield case('goblin diplomacy done: one general only', talk(0) + [H(1)], 1, tlt=44, npcs=(WARTFACE,))
    yield case('goblin diplomacy done: a draw of 0', talk(0), 0, tlt=44, draws=[0])
