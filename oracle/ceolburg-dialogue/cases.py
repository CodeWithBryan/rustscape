"""Cases for ceolburg-dialogue: what the original CeolburgDialogue do, recorded by
oracle/ceolburg-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, kdraws: IntArray.random()'s draws) plus the
quest kit's `questClasses` (DeathPlateau) and `questStages`. Actions: `register`, `openId` (Talk-to), `openArgs` (a
null NPC), `handle` (Continue). `sweep` is the index of an action whose recorded calls each fail once in turn, or None.
"""

QUEST = 'content.region.asgarnia.burthorpe.quest.deathplateau.DeathPlateau'
INDEX = 44            # DeathPlateau's index
PKG = 'content.region.asgarnia.burthorpe.dialogue.'
VILLAGERS = {k: v for k, v in {'Breoca': (1084, 3, 3), 'Ceolburg': (1089, 3, 3), 'Hild': (1090, 3, 3), 'Hygd': (1088, 3, 3),
             'Ocga': (1085, 3, 3), 'Penda': (1087, 5, 12)}.items() if k == 'Ceolburg'}

NEEDED_EVENTS = ['kotlinRandom']


def H(b):
    return {'op': 'handle', 'b': b}


def C(n):
    return [H(1)] * n


def case(name, npc, actions, sweep=None, stage=0, registered=True, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', [npc])
    out['questClasses'] = [QUEST] if registered else []
    out['questStages'] = {str(INDEX): stage}
    return out, sweep


def cases():
    for name, (npc, complete, before) in VILLAGERS.items():
        start = [{'op': 'register', 'class': PKG + name + 'Dialogue'}, {'op': 'openId', 'key': npc, 'npc': 0}]
        yield case(f'{name}: hi', npc, start, 1, kdraws=[0])
        for stage, count in [(0, before), (99, before), (100, complete)]:
            for draw in range(count):
                yield case(f'{name} at {stage}: line {draw + 1}', npc, start + C(3), 2, stage=stage, kdraws=[draw])
        yield case(f'{name}: unregistered', npc, start + C(1), 2, registered=False, kdraws=[1])
        yield case(f'{name}: no npc', npc, [start[0], {'op': 'openArgs', 'key': npc, 'args': [None]}], None)
