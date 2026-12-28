"""Cases for bartender-dialogue: what the original BartenderDialogue (and the BartenderDialogueFile it opens) does,
recorded by oracle/bartender-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, `inventory`, `attrs`, ...) plus the quest
kit's `questClasses` (DesertTreasure, registered through ClassScanner's QUEST branch) and `questStages`. Actions:
`register` (the dialogue), `openId` (Talk-to), `openArgs`, `handle` (Continue; an option is its button).
"""

BEER = '/save:quest:deserttreasure-boughtbeer'
COINS = 995
BREW = 4627
UNSTACKABLE = [BREW]
STACKABLE = [COINS]

NEEDED_EVENTS = ['ContentAPI.getAttribute', 'ContentAPI.inInventory', 'removeItem', 'ContentAPI.addItemOrDrop',
                 'ContentAPI.setAttribute', 'setVarbit']

CLASS = 'content.region.desert.quest.deserttreasure.BartenderDialogue'
QUEST = 'content.region.desert.quest.deserttreasure.DesertTreasure'
NPC = 1921
INDEX = 45            # DesertTreasure's index

REGISTER = {'op': 'register', 'class': CLASS}
TALK = {'op': 'openId', 'key': NPC, 'npc': 0}
START = [REGISTER, TALK]


def H(b):
    return {'op': 'handle', 'b': b}


def O(n):
    """Option n of an options interface: its button n + 1 (the first line is the title)."""
    return H(n + 1)


def C(n):
    return [H(1)] * n


def case(name, actions, sweep=None, stage=0, registered=True, attrs=None, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', [NPC])
    out.setdefault('unstackable', UNSTACKABLE)
    out.setdefault('stackable', STACKABLE)
    # DesertTreasure.updateVarps (from setQuestStage) asks whether the ring of visibility (4657, the ring slot) is worn.
    out.setdefault('equipSlots', {'4657': 12})
    out.setdefault('worn', {})
    out['questClasses'] = [QUEST] if registered else []
    out['questStages'] = {str(INDEX): stage}
    if attrs:
        out['attrs'] = attrs
    return out, sweep


def walk(name, actions, depth, swept=(), **kw):
    """`actions`, then Continue up to `depth` times: one case per prefix (the last a Continue past the end); the
    prefixes whose Continue count is in `swept` sweep their last action."""
    for n in range(depth + 1):
        path = actions + C(n)
        yield case(f'{name}: {n} continues', path, len(path) - 1 if n in swept else None, **kw)


def cases():
    BOUGHT = {BEER: True}
    # The world's bank `remove`: the dialogue-dsl adapter's removeItem(player, Item) answer.
    RICH = dict(inventory={str(COINS): 650}, bank={'remove': True})
    for s in (0, 4):
        yield from walk(f'stage {s}', START, 1, (0, 1) if s == 0 else (), stage=s)
    # Stage 5 before the beer.
    yield from walk('stage 5 no beer', START, 1, (0, 1), stage=5)
    menu = START + C(1)
    yield from walk('stage 5: ask about treasure', menu + [O(1)], 3, (2, 3), stage=5)
    yield from walk('stage 5: buy, too few coins', menu + [O(2)], 1, (0, 1), stage=5,
                    inventory={str(COINS): 649})
    yield from walk('stage 5: buy', menu + [O(2)], 1, (0,), stage=5, **RICH)
    buy = menu + [O(2), H(1)]
    yield from walk('stage 5: buy a beer', buy + [O(1)], 2, (0, 1), stage=5, **RICH)
    yield from walk('stage 5: buy a beer, the removal refused', buy + [O(1)], 1, (0,), stage=5,
                    inventory={str(COINS): 650}, bank={'remove': False})
    yield from walk('stage 5: do not buy', buy + [O(2)], 1, (0, 1), stage=5, **RICH)
    yield case('stage 5: buy menu, an unlisted button', buy + [H(9)], len(buy), stage=5, **RICH)
    yield case('stage 5: menu, an unlisted button', menu + [H(9)], len(menu), stage=5)
    # A beer bought before: the talk, then each question.
    yield from walk('stage 5 bought', START, 4, (0, 3, 4), stage=5, attrs=BOUGHT)
    talk = START + C(4)
    for n, depth in ((1, 3), (2, 5), (3, 3)):
        yield from walk(f'stage 5 bought: option {n}', talk + [O(n)], depth, (depth,) if n != 2 else (4, 5),
                        stage=5, attrs=BOUGHT)
    yield case('stage 5 bought: a female player', talk + [O(1), H(1)], len(talk) + 1, stage=5, attrs=BOUGHT,
               male=False)
    yield case('stage 5: a stored non-boolean', START, 1, stage=5, attrs={BEER: 1})
    # Stages 6 to 11.
    for s in (6, 9, 11):
        yield from walk(f'stage {s} no beer', START, 1, (0, 1) if s == 6 else (), stage=s)
        yield from walk(f'stage {s} bought', START, 4, (4,) if s == 6 else (), stage=s, attrs=BOUGHT)
    for n, depth in ((1, 3), (2, 5), (3, 3), (4, 4)):
        yield from walk(f'stage 7 bought: option {n}', talk + [O(n)], depth, (depth,), stage=7, attrs=BOUGHT)
    yield from walk('stage 100', START, 1, (0, 1), stage=100)
    yield case('stage 100: a female player', START, 1, stage=100, male=False)
    for s in (12, 99, -1):
        yield case(f'stage {s}: no clause', START + C(1), 1, stage=s)
    yield case('unregistered: stage 5, the diamonds', talk + [O(2)] + C(5), None, stage=5, attrs=BOUGHT,
               registered=False)
    yield case('opened with nothing', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': []}], 1)
