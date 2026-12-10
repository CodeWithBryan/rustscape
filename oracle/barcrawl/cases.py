"""Cases for the barcrawl oracle: what the original BarcrawlManager, BarcrawlType, BarcrawlDialogue and the Barbarian
Outpost guard's BarbarianGuardDialogue do, recorded by oracle/barcrawl/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, ...) plus the kit's containers (`inventory`,
`bankItems`, `stackable`, `unstackable`, `freeSlots`) and `skills` (Skills.getLevel). Actions: the kit's `register`,
`openId` (Talk-to), `openArgs` (the course's open(384) without args) and `handle` (Continue is button 1, option k
is button k + 1), and this oracle's `login`, `parse` (`save`: the save's JSON), `save`, `read`, `talkBar` (`id`),
`bar` (`type`, `call`: "message" with `start`, or "effect") and `pulses`.
"""

GUARD_CLASS = 'content.global.skill.agility.BarbarianOutpostCourse$BarbarianGuardDialogue'
BAR_CLASS = 'content.region.kandarin.barcrawl.BarcrawlDialogue'
CARD, COINS = 455, 995

# Each type with its NPC ids and price, in ordinal order.
TYPES = [
    ('BLUE_MOON', [733], 50, 2), ('BLUEBERRY_BAR', [848], 10, 1), ('DEADMAN_CHEST', [735], 15, 1),
    ('DRAGON_INN', [739], 12, 1), ('FLYING_HORSE_INN', [737], 8, 1), ('FORESTERS_ARMS', [738], 18, 1),
    ('JOLLY_BOAR', [731], 10, 1), ('KARAMJA_SPIRITS', [568], 7, 1), ('RISING_SUNN_INN', [3217, 736], 70, 2),
    ('RUSTY_ANCHOR_INN', [734], 8, 1),
]

NEEDED_EVENTS = ['setAttribute', 'getAttribute', 'openInterface', 'text', 'dmessage', 'sendChat', 'manualHit',
                 'updateLevel', 'skillLevel', 'camera', 'submitPulse', 'runPulse', 'lock', 'containsItem', 'remove',
                 'add', 'groundCreatePlayer']

LOGIN = {'op': 'login'}
SAVE = {'op': 'save'}
C = {'op': 'handle', 'b': 1}
PULSES = {'op': 'pulses'}


def O(k):
    """Option k of an options interface."""
    return {'op': 'handle', 'b': k + 1}


def parse(save):
    return {'op': 'parse', 'save': save}


def crawl(started=True, bars=None):
    return {'barCrawl': {'started': started, 'bars': [False] * 10 if bars is None else bars}}


DONE = [True] * 10
SOME = [True, False, True, True, False, False, True, False, False, True]


def case(name, actions, sweep=None, **world):
    out = dict(name=name, actions=actions)
    out['stackable'] = [COINS]
    out['unstackable'] = [CARD]
    out.update(world)
    return out, sweep


def cases():
    # The login listener and the save hooks.
    yield case('login', [LOGIN], 0)
    yield case('login, save', [LOGIN, SAVE], 1)
    yield case('save without the login listener', [SAVE], 0)
    yield case('parse, save', [LOGIN, parse(crawl(True, SOME)), SAVE], 1)
    yield case('parse finished, not started', [LOGIN, parse(crawl(False, DONE)), SAVE], 2)
    yield case('parse without barCrawl', [LOGIN, parse({}), SAVE], 1)
    yield case('parse null barCrawl', [LOGIN, parse({'barCrawl': None}), SAVE], 1)
    yield case('parse without the login listener', [parse(crawl(True, SOME)), SAVE], 0)
    yield case('parse barCrawl not an object', [LOGIN, parse({'barCrawl': 5}), SAVE], 1)
    yield case('parse bars not an array', [LOGIN, parse({'barCrawl': {'started': True, 'bars': True}}), SAVE], 1)
    yield case('parse started missing', [LOGIN, parse({'barCrawl': {'bars': SOME}}), SAVE], 1)
    yield case('parse started a number', [LOGIN, parse({'barCrawl': {'started': 1, 'bars': SOME}}), SAVE], 1)
    yield case('parse bars missing', [LOGIN, parse({'barCrawl': {'started': True}}), SAVE], 1)
    yield case('parse a null bar', [LOGIN, parse(crawl(True, [True, None] + [False] * 8)), SAVE], 1)
    yield case('parse a bar a number', [LOGIN, parse(crawl(True, [True, True, 0] + [False] * 7)), SAVE], 1)
    yield case('parse eleven bars', [LOGIN, parse(crawl(True, [True] * 11)), SAVE], 1)
    yield case('parse three bars', [LOGIN, parse(crawl(False, [True, True, True])), SAVE], 1)
    # The card.
    yield case('read: fresh', [LOGIN, {'op': 'read'}], 1)
    yield case('read: some bars', [LOGIN, parse(crawl(True, SOME)), {'op': 'read'}], 2)
    yield case('read: finished', [LOGIN, parse(crawl(True, DONE)), {'op': 'read'}], 2)
    yield case('read: without the login listener', [{'op': 'read'}], 0)
    # Each type's messages and effect, called directly.
    for name, _, _, _ in TYPES:
        for start in (True, False):
            yield case(f'{name}: message({start})', [{'op': 'bar', 'type': name, 'call': 'message', 'start': start}], 0)
        yield case(f'{name}: effect', [{'op': 'bar', 'type': name, 'call': 'effect'}], 0, skills={'3': 47})
    yield case('FLYING_HORSE_INN: effect at 99 hitpoints', [{'op': 'bar', 'type': 'FLYING_HORSE_INN', 'call': 'effect'}],
               0, skills={'3': 99})
    yield case('FLYING_HORSE_INN: effect at 6 hitpoints', [{'op': 'bar', 'type': 'FLYING_HORSE_INN', 'call': 'effect'}],
               0, skills={'3': 6})
    yield case('RISING_SUNN_INN: the camera reset', [{'op': 'bar', 'type': 'RISING_SUNN_INN', 'call': 'message', 'start': True},
                                                     PULSES], 1)
    # The barcrawl dialogue for every bartender.
    for name, ids, price, lines in TYPES:
        for npc in ids:
            start = [LOGIN, parse(crawl(True)), {'op': 'register', 'class': BAR_CLASS}, {'op': 'talkBar', 'id': npc}]
            buy = start + [C] * lines + [C]
            yield case(f'{name} {npc}: the drink', buy + [PULSES, SAVE], len(buy) - 1, npcs=[npc],
                       inventory={str(COINS): price + 3}, skills={'3': 30})
            yield case(f'{name} {npc}: the pulse', buy + [PULSES, SAVE], len(buy), npcs=[npc],
                       inventory={str(COINS): price}, skills={'3': 30})
            yield case(f'{name} {npc}: no coins', buy + [PULSES, SAVE], len(buy) - 1, npcs=[npc],
                       inventory={str(COINS): price - 1})
        yield case(f'{name}: open', [LOGIN, {'op': 'register', 'class': BAR_CLASS}, {'op': 'talkBar', 'id': ids[0]}], 2,
                   npcs=[ids[0]])
    yield case('barcrawl dialogue: no type', [LOGIN, {'op': 'register', 'class': BAR_CLASS}, {'op': 'talkBar', 'id': 1}, C],
               3, npcs=[1])
    yield case('barcrawl dialogue: without the login listener',
               [{'op': 'register', 'class': BAR_CLASS}, {'op': 'talkBar', 'id': 734}, C, C, PULSES, SAVE], 3, npcs=[734],
               inventory={str(COINS): 8})
    yield case('barcrawl dialogue: not registered', [LOGIN, {'op': 'talkBar', 'id': 734}], 1, npcs=[734])
    # The guard, opened by the course (no args) or Talk-to.
    reg = {'op': 'register', 'class': GUARD_CLASS}
    course = {'op': 'openArgs', 'key': 384, 'args': []}
    talk = {'op': 'openId', 'key': 384, 'npc': 0}
    for via, opener in [('course', course), ('talk', talk)]:
        fresh = [LOGIN, reg, opener]
        yield case(f'guard ({via}): greeting', fresh, 2, npcs=[384])
        yield case(f'guard ({via}): money', fresh + [C, O(2), C, C], 5, npcs=[384])
        yield case(f'guard ({via}): not a barbarian', fresh + [C, O(1), C, C, O(1), C], 5, npcs=[384])
        challenge = fresh + [C, O(1), C, C, O(2), C, C]
        yield case(f'guard ({via}): the challenge', challenge + [C, C, C, C, SAVE], len(challenge), npcs=[384])
    fresh = [LOGIN, reg, course]
    challenge = fresh + [C, O(1), C, C, O(2), C, C]
    yield case('guard: the card dropped', challenge + [C, C, C, C, SAVE], len(challenge), npcs=[384], freeSlots=0)
    yield case('guard: a restart resets the bars', [LOGIN, parse(crawl(False, SOME)), reg, course, C, O(1), C, C, O(2), C, C, C, SAVE],
               11, npcs=[384])
    yield case('guard: finished, not started', [LOGIN, parse(crawl(False, DONE)), reg, course, C, O(1), C, C], 6, npcs=[384])
    yield case('guard: finished, the gate again', [LOGIN, parse(crawl(False, DONE)), reg, course, C, O(1), C, C, C], 7, npcs=[384])
    yield case('guard: without the login listener', [reg, course, C, O(1), C, C, O(2), C, C, C, C, C, C, SAVE], 9, npcs=[384])
    started = [LOGIN, parse(crawl(True, SOME)), reg, course]
    yield case('guard: how is it coming along', started, 3, npcs=[384], inventory={str(CARD): 1})
    yield case('guard: not finished', started + [C, C, C], 4, npcs=[384], inventory={str(CARD): 1})
    yield case('guard: not finished, card in the bank', started + [C, C, C], 4, npcs=[384], bankItems={str(CARD): 1})
    yield case('guard: lost the card', started + [C, C, C, C, C, C, SAVE], 4, npcs=[384])
    done = [LOGIN, parse(crawl(True, DONE)), reg, course]
    yield case('guard: the hand-in', done + [C, C, C, C, SAVE], 5, npcs=[384], inventory={str(CARD): 1})
    yield case('guard: the hand-in, card in both', done + [C, C, C, C, SAVE], 5, npcs=[384], inventory={str(CARD): 1},
               bankItems={str(CARD): 1})
    yield case('guard: the hand-in, card in the bank only', done + [C, C, C, C, SAVE], 5, npcs=[384], bankItems={str(CARD): 1})
    yield case('guard: the hand-in (talk)', [LOGIN, parse(crawl(True, DONE)), reg, talk, C, C, C, C], 5, npcs=[384],
               inventory={str(CARD): 1})
    yield case('guard: finished, lost the card', done + [C, C, C], 4, npcs=[384])
    yield case('guard: close mid-way', fresh + [C, {'op': 'close'}, C], None, npcs=[384])
