"""Cases for sir-prysin-dialogue: what the original SirPyrsinDialogue, DemonSlayerPlugin and DSlayerDrainPlugin do,
recorded by oracle/sir-prysin-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, attrs, inventory, bankItems, equipment, room,
freeSlots, `at`: the player's location, `npcAt`: an NPC's) plus the quest kit's `questClasses` (DemonSlayer,
registered through ClassScanner's QUEST branch), `questStages` and `demonSlayer` (the saved poured flags). Actions:
`register` (Sir Prysin's dialogue), `registerOption` (a handler's newInstance), `openId` (Talk-to), `openArgs` (the
drain's open(883, 883, "key")), `sceneryOption`, `option` (an NPC option), `useWith` (an item on a scenery), `handle`
(Continue; an option is its button) and `pulse` (one run of the Silverlight pulse).
`sweep` is the index of an action whose recorded calls each fail once in turn, or None.
"""

CLASS = 'content.region.misthalin.varrock.quest.demonslayer.SirPyrsinDialogue'
PLUGIN = 'content.region.misthalin.varrock.quest.demonslayer.DemonSlayerPlugin'
DRAIN = 'content.region.misthalin.varrock.quest.demonslayer.DSlayerDrainPlugin'
QUEST = 'content.region.misthalin.varrock.quest.demonslayer.DemonSlayer'
PRYSIN, DELRITH, WEAKENED = 883, 879, 880
INDEX = 16            # DemonSlayer's index
SILVERLIGHT, FIRST, SECOND, THIRD = 2402, 2401, 2400, 2399
COINS, WATER, BUCKET = 995, 1929, 1925
KEYS = {str(FIRST): 1, str(SECOND): 1, str(THIRD): 1}
DRAIN_ID, SEWER_KEY = 17424, 17429
DRAIN_AT, SEWER_AT = (3225, 3496, 0), (3237, 9858, 0)

NEEDED_EVENTS = ['add', 'remove', 'containsItem', 'submitPulse', 'teleportLocation', 'npcLock', 'npcUnlock',
                 'npcTransform', 'walkReset', 'pulseClear', 'faceLocation', 'face', 'animate', 'setAttribute',
                 'lockForever', 'unlock', 'combatAttack', 'addHandler', 'demonSlayer']

SETUP = [{'op': 'register', 'class': CLASS}, {'op': 'registerOption', 'class': PLUGIN},
         {'op': 'registerOption', 'class': DRAIN}]
N = len(SETUP)
TALK = {'op': 'openId', 'key': PRYSIN, 'npc': 0}
DRAIN_LINE = {'op': 'openArgs', 'key': PRYSIN, 'args': [PRYSIN, 'key']}


def H(b=1):
    return {'op': 'handle', 'b': b}


def O(n):
    """Option n of an options interface: its button n + 1 (the first line is the title)."""
    return H(n + 1)


def C(n):
    """n Continues."""
    return [H(1)] * n


def P(n=1):
    return [{'op': 'pulse', 'i': 0}] * n


def S(id, option, at):
    return {'op': 'sceneryOption', 'id': id, 'option': option, 'at': list(at)}


def NPC_OPTION(i, option):
    return {'op': 'option', 'npc': i, 'option': option}


def USE(item, with_=DRAIN_ID, at=DRAIN_AT):
    return {'op': 'useWith', 'item': item, 'with': with_, 'at': list(at)}


def case(name, actions, sweep=None, stage=0, registered=True, attrs=None, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', [PRYSIN, DELRITH, WEAKENED])
    out.setdefault('unstackable', [SILVERLIGHT, FIRST, SECOND, THIRD, WATER, BUCKET])
    out.setdefault('stackable', [COINS])
    out['attrs'] = dict(attrs or {})
    out['questClasses'] = [QUEST] if registered else []
    out['questStages'] = {str(INDEX): stage}
    return out, sweep


def walk(name, prefix, steps, **kw):
    """Each prefix of `steps` after `prefix`, the last action swept, then one Continue past the end."""
    for n in range(len(steps) + 1):
        actions = prefix + steps[:n]
        yield case(f'{name} {n}', actions, len(actions) - 1, **kw)
    yield case(f'{name}: past the end', prefix + steps + [H()], None, **kw)


START = SETUP + [TALK]


def default_walks(name, stage, **kw):
    """handleDefault from the greeting: the two (three after the quest) options."""
    yield from walk(f'{name}: adventurer', START, C(1) + [O(1)] + C(2), stage=stage, **kw)
    yield from walk(f'{name}: not sure', START, C(1) + [O(2)] + C(2), stage=stage, **kw)
    yield case(f'{name}: unknown option', START + C(1) + [H(9)], N + 2, stage=stage, **kw)


def story():
    """Stage 10's story from Gypsy Aris's name to the options of stage 72."""
    return C(1) + [O(3)] + C(2)


def cases():
    yield case('registration', SETUP, 0)
    for i in range(1, N):
        yield case(f'registration {i}', SETUP, i)
    yield case('greeting', START, N)
    yield case('unregistered quest', START, N, registered=False)
    # Before the quest and after it.
    yield from default_walks('0', 0)
    yield from default_walks('100', 100)
    another = START + C(1) + [O(3)]
    for where, kw in [('inventory', {'inventory': {str(SILVERLIGHT): 1}}),
                      ('bank', {'bankItems': {str(SILVERLIGHT): 1}}),
                      ('equipment', {'equipment': {str(SILVERLIGHT): 1}})]:
        yield from walk(f'100: another, held in the {where}', another, C(1), stage=100, **kw)
    yield from walk('100: another, bought', another, C(2), stage=100, inventory={str(COINS): 500})
    yield from walk('100: another, bought with more', another, C(2), stage=100, inventory={str(COINS): 900})
    yield from walk('100: another, too poor', another, C(2), stage=100, inventory={str(COINS): 499})
    yield case('100: another, the coins not removed', another + C(1), N + 3, stage=100,
               inventory={str(COINS): 500}, room=0)
    # Stage 10: the options, the two default ones, the story.
    yield from walk('10: adventurer', START, C(1) + [O(1)] + C(2), stage=10)
    yield from walk('10: not sure', START, C(1) + [O(2)] + C(2), stage=10)
    yield case('10: unknown first option', START + C(1) + [H(9)], N + 2, stage=10)
    s = START + story()
    yield from walk('10: story', START, story(), stage=10)
    yield case('10: story, unknown option', s + [H(9)], len(s), stage=10)
    for o in (1, 2):
        head = C(4) if o == 1 else C(7)
        w = s + [O(o)] + head
        yield from walk(f'10: silverlight, option {o}', s, [O(o)] + head, stage=10)
        yield case(f'10: silverlight, option {o}, unknown', w + [H(9)], len(w), stage=10)
        for g in (1, 2):
            tail = C(15)
            yield from walk(f'10: silverlight {o}, crystal ball {g}', w, [O(g)] + tail, stage=10)
    # The options of stage 72 (and 112, 123) after the full story.
    k = s + [O(1)] + C(4) + [O(1)] + C(15)
    yield case('10: the key options', k, len(k) - 1, stage=10)
    yield case('10: the key options, unknown', k + [H(9)], len(k), stage=10)
    yield from walk('10: key hunting', k, [O(3)] + C(2), stage=10)
    rovin = k + [O(1)] + C(2)
    yield from walk('10: Rovin', k, [O(1)] + C(2), stage=10)
    yield case('10: Rovin, unknown', rovin + [H(9)], len(rovin), stage=10)
    yield from walk('10: Rovin, his key', rovin, [O(1)] + C(6), stage=10)
    yield from walk('10: Rovin, the wizard', rovin, [O(2)] + C(3), stage=10)
    yield from walk('10: Rovin, key hunting', rovin, [O(3)] + C(2), stage=10)
    wizard = k + [O(2)] + C(3)
    yield from walk('10: the wizard', k, [O(2)] + C(3), stage=10)
    yield case('10: the wizard, unknown', wizard + [H(9)], len(wizard), stage=10)
    yield from walk('10: the wizard, Rovin', wizard, [O(1)] + C(2), stage=10)
    yield from walk('10: the wizard, key hunting', wizard, [O(2)] + C(2), stage=10)
    # Stage 20: the keys missing (each one held alone), the reminders.
    for held in ({}, {str(FIRST): 1}, {str(FIRST): 1, str(SECOND): 1}, {str(SECOND): 1, str(THIRD): 1}):
        yield case(f'20: keys {sorted(held)}', START + C(1), N + 1, stage=20, inventory=held)
    yield from walk('20: the reminder', START, C(2) + [O(1)] + C(4), stage=20)
    yield from walk('20: still looking', START, C(2) + [O(2)] + C(2), stage=20)
    yield case('20: unknown option', START + C(2) + [H(9)], N + 3, stage=20)
    # The three keys: no room, the pulse to its end.
    yield from walk('20: all three keys', START, C(2), stage=20, inventory=KEYS)
    yield case('20: no room for Silverlight', START + C(3), N + 3, stage=20, inventory=KEYS, freeSlots=0)
    yield from walk('20: no room, past', START + C(3), C(1), stage=20, inventory=KEYS, freeSlots=0)
    box = START + C(3)
    yield from walk('20: the Silverlight pulse', box, P(14), stage=20, inventory=KEYS, npcAt=[3204, 3469, 0])
    yield from walk('20: the pulse, Prysin elsewhere', box + P(1), P(2), stage=20, inventory=KEYS,
                    npcAt=[3206, 3472, 0])
    yield from walk('20: the pulse, a key gone', box + P(12), P(2), stage=20, inventory=KEYS, room=2,
                    npcAt=[3204, 3469, 0])
    yield case('20: the pulse, no room at the end', box + P(13), N + 4 + 12, stage=20, inventory=KEYS, room=0,
               npcAt=[3204, 3469, 0])
    yield from walk('20: the pulse, then talk', box + P(14), [H()], stage=20, inventory=KEYS, npcAt=[3204, 3469, 0])
    # The drain's line.
    yield from walk('20: the drain line', SETUP + [DRAIN_LINE], C(2), stage=20)
    yield case('10: the drain line', SETUP + [DRAIN_LINE], N, stage=10)
    # Stage 30: Silverlight held or lost.
    yield from walk('30: lost', START, C(3), stage=30)
    yield case('30: lost, no room', START + C(2), N + 2, stage=30, room=0)
    for where, kw in [('inventory', {'inventory': {str(SILVERLIGHT): 1}}),
                      ('bank', {'bankItems': {str(SILVERLIGHT): 1}}),
                      ('equipment', {'equipment': {str(SILVERLIGHT): 1}})]:
        yield from walk(f'30: held in the {where}', START, C(3), stage=30, **kw)
    # DemonSlayerPlugin: the drain's search, the sewer key, Delrith.
    for stage in (0, 10, 20, 30):
        yield case(f'drain search {stage}', SETUP + [S(DRAIN_ID, 'search', DRAIN_AT)], N, stage=stage)
    yield from walk('drain search, the line', SETUP + [S(DRAIN_ID, 'search', DRAIN_AT)], C(2), stage=20)
    for stage in (10, 20, 30):
        yield case(f'sewer key {stage}', SETUP + [S(SEWER_KEY, 'take', SEWER_AT)], N, stage=stage,
                   attrs={'demon-slayer:poured': True, 'demon-slayer:just-poured': True})
    yield case('sewer key, no room', SETUP + [S(SEWER_KEY, 'take', SEWER_AT)], N, stage=20, room=0, freeSlots=0)
    yield case('sewer key, no room, slots', SETUP + [S(SEWER_KEY, 'take', SEWER_AT)], N, stage=20, room=0,
               freeSlots=3)
    yield case('sewer key, no room, stage 10', SETUP + [S(SEWER_KEY, 'take', SEWER_AT)], N, stage=10, freeSlots=0)
    yield case('sewer key, then Continue', SETUP + [S(SEWER_KEY, 'take', SEWER_AT), H()], N + 1, stage=20)
    yield case('drain, other option', SETUP + [S(DRAIN_ID, 'take', DRAIN_AT)], N, stage=20)
    for stage in (20, 30):
        yield case(f'Delrith, no Silverlight {stage}', SETUP + [NPC_OPTION(1, 'attack')], N, stage=stage)
        yield case(f'Delrith, in the inventory {stage}', SETUP + [NPC_OPTION(1, 'attack')], N, stage=stage,
                   inventory={str(SILVERLIGHT): 1})
        yield case(f'Delrith, wielded {stage}', SETUP + [NPC_OPTION(1, 'attack')], N, stage=stage,
                   equipment={str(SILVERLIGHT): 1})
        yield case(f'weakened Delrith {stage}', SETUP + [NPC_OPTION(2, 'banish')], N, stage=stage)
    yield case('Prysin, no option', SETUP + [NPC_OPTION(0, 'attack')], N, stage=30)
    # DSlayerDrainPlugin: the bucket of water poured.
    water = {str(WATER): 1}
    for stage in (10, 20, 30):
        yield case(f'pour {stage}', SETUP + [USE(WATER)], N, stage=stage, inventory=water)
    yield from walk('pour 20: the key washed', SETUP + [USE(WATER)], C(1), stage=20, inventory=water)
    yield case('pour 20: just poured', SETUP + [USE(WATER)], N, stage=20, inventory=water,
               attrs={'demon-slayer:just-poured': True})
    yield case('pour 20: just poured false', SETUP + [USE(WATER)], N, stage=20, inventory=water,
               attrs={'demon-slayer:just-poured': False})
    yield case('pour 20: just poured, not a flag', SETUP + [USE(WATER)], N, stage=20, inventory=water,
               attrs={'demon-slayer:just-poured': 1})
    yield case('pour 20: poured before', SETUP + [USE(WATER)], N, stage=20, inventory=water, demonSlayer=[True, False])
    for where, kw in [('inventory', {'inventory': {str(WATER): 1, str(FIRST): 1}}),
                      ('bank', {'inventory': water, 'bankItems': {str(FIRST): 1}}),
                      ('equipment', {'inventory': water, 'equipment': {str(FIRST): 1}})]:
        yield case(f'pour 20: the key in the {where}', SETUP + [USE(WATER)], N, stage=20,
                   demonSlayer=[True, False], **kw)
    yield case('pour: no water', SETUP + [USE(WATER)], N, stage=20)
    yield case('pour: other item', SETUP + [USE(BUCKET)], N, stage=20, inventory={str(BUCKET): 1})
    yield case('pour: twice', SETUP + [USE(WATER), H(), USE(WATER)], N + 2, stage=20,
               inventory={str(WATER): 2})
    yield case('pour, then the key', SETUP + [USE(WATER), H(), S(SEWER_KEY, 'take', SEWER_AT)], N + 2, stage=20,
               inventory=water)
