"""Cases for dark-mage-dialogue: what the original does, recorded by oracle/dark-mage-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, attrs, items, male, ...: see
oracle/dialogue-dsl/Harness.java `world`) plus the kit's (`settings`: null for no settings, `serverName`)
and its `actions`. Actions: `register` (class: the scanned name), `openId` (key, npc: an index into npcs),
`openArgs` (key, args: open(id, args...); true/false, ints, strings, null, {"npc": i}, {"item": [id, n]}),
`handle` (c: interface, b: button, the Continue packet), `close`, `input` (v), `closeEvent` and the other
dialogue-dsl actions. `sweep` is the index of an action whose recorded calls each fail once in turn, or None.
"""

CLASS = 'content.global.skill.runecrafting.abyss.DarkMageDialogue'
NPC = 2262

# Recorded call names the corpus must reach (the generator fails without them).
NEEDED_EVENTS = ['pouchManager.repair']

REGISTER = dict(op='register', **{'class': CLASS})
TALK = [REGISTER, dict(op='openId', key=NPC, npc=0)]


def cont(n=1):
    return [dict(op='handle', b=1)] * n


def option(b):
    return [dict(op='handle', b=b + 1)]


def cases():
    # Talk: hello, Quiet!, then the four options.
    for b, after, name in [(1, 5, 'why'), (2, 6, 'what'), (4, 2, 'sorry')]:
        yield dict(name=name, npcs=[NPC], actions=TALK + cont(2) + option(b) + cont(after)), None
    for repair in [True, False]:
        actions = TALK + cont(2) + option(3) + cont(4)
        yield dict(name=f'repair-asked-{repair}', npcs=[NPC], pouchRepair=repair, actions=actions), len(TALK) + 4
        # AbyssPlugin's repair-pouches: open(id, npc, true).
        opened = [REGISTER, dict(op='openArgs', key=NPC, args=[{'npc': 0}, True])]
        yield dict(name=f'repair-pouches-{repair}', npcs=[NPC], pouchRepair=repair,
                   actions=opened + cont(3)), 1
    # Closing mid-way.
    yield dict(name='close', npcs=[NPC], actions=TALK + cont(1) + [dict(op='close')] + cont(1)), None
