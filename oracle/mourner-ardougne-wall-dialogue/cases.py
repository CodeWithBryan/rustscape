"""Cases for mourner-ardougne-wall-dialogue: what the original does, recorded by oracle/mourner-ardougne-wall-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, attrs, items, male, ...: see
oracle/dialogue-dsl/Harness.java `world`) plus the kit's (`settings`: null for no settings, `serverName`)
and its `actions`. Actions: `register` (class: the scanned name), `openId` (key, npc: an index into npcs),
`openArgs` (key, args: open(id, args...); true/false, ints, strings, null, {"npc": i}, {"item": [id, n]}),
`handle` (c: interface, b: button, the Continue packet), `close`, `input` (v), `closeEvent` and the other
dialogue-dsl actions. `sweep` is the index of an action whose recorded calls each fail once in turn, or None.
"""

CLASS = 'content.region.kandarin.ardougne.quest.plaguecity.dialogue.mourners.MournerArdougneWallDialogue'
NPC = 719

# Recorded call names the corpus must reach (the generator fails without them).
NEEDED_EVENTS = []


def cases():
    yield from ()
    # A first case to adapt: register, talk to the NPC, then Continue on the chatbox.
    # talk = [dict(op='register', **{'class': CLASS}), dict(op='openId', key=NPC, npc=0)]
    # yield dict(name='talk', npcs=[NPC], actions=talk + [dict(op='handle', c=241, b=5)]), 1
