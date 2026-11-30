"""Cases for lumbridge-guide-dialogue: what the original does, recorded by oracle/lumbridge-guide-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, attrs, items, male, quests, noLocation, ...:
see oracle/dialogue-dsl/Harness.java `world`) plus the kit's (`settings`: null for no settings, `serverName`) and
the kit stand-ins' (oracle/content-kit/stand-ins): `staff` (isStaff, default false), `ironman` (the IronmanMode
name, default NONE, null for a null mode) and `combatLevel` (default 3). Actions: `register` (class: the scanned
name), `openId` (key, npc: an index into npcs), `handle` (c: interface, b: button, the Continue packet), `close` and
the other dialogue-dsl actions. `sweep` is the index of an action whose recorded calls each fail once in turn, or
None. The plugin does not override open: DialoguePlugin.open runs handle(0, 0). Topics: the shown topics are
buttons 2 and up in their order; a skipPlayer topic re-runs handle at its stage.
"""

CLASS = 'content.region.misthalin.lumbridge.dialogue.LumbridgeGuideDialogue'
NPC = 2244

# Recorded call names the corpus must reach (the generator fails without them): every service of the port.
NEEDED_EVENTS = ['isStaff', 'isIronman', 'questStage', 'combatLevel', 'finishTask', 'moderatorTeleport',
                 'ironmanMode', 'setIronmanMode', 'graphicsSend', 'location', 'closeChatbox']

REGISTER = {'op': 'register', 'class': CLASS}
TALK = {'op': 'openId', 'key': NPC, 'npc': 0}
CLOSE = {'op': 'close'}
DONE = {'COOKS_ASSISTANT': 100, 'SHEEP_SHEARER': 100}


def H(b, c=None):
    """The Continue packet: interp.handle(c, b)."""
    action = {'op': 'handle', 'b': b}
    if c is not None:
        action['c'] = c
    return action


def case(name, actions, sweep=None, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', [NPC])
    return out, sweep


def cases():
    start = [REGISTER, TALK]
    topics = start + [H(1)]
    # The greeting (stage 0, from open's handle(0, 0)), then the topics: four, and the bank for a player who is
    # neither staff nor an ironman.
    yield case('greeting', start, 1)
    yield case('topics', topics, 2)
    # Where to find a quest, by the Cook's Assistant and Sheep Shearer stages (complete is stage 100); the answer
    # ends the dialogue (END_DIALOGUE), the next Continue closes it.
    yield case('quest cook', topics + [H(2), H(1), H(1)], 4)
    yield case('quest cook question', topics + [H(2)], 3)
    yield case('quest fred', topics + [H(2), H(1), H(1)], 4, quests={'COOKS_ASSISTANT': 100})
    yield case('quest accomplished', topics + [H(2), H(1), H(1)], 4, quests=DONE)
    yield case('quest cook stage 99', topics + [H(2), H(1)], None, quests={'COOKS_ASSISTANT': 99, 'SHEEP_SHEARER': 100})
    # What to fight, by combat level: below 30 three more lines and back to the topics; 30 and up the end.
    yield case('monsters low', topics + [H(3)] + [H(1)] * 5, 4)
    yield case('monsters low lines', topics + [H(3), H(1), H(1)], 5)
    yield case('monsters back to topics', topics + [H(3)] + [H(1)] * 4, 7)
    yield case('monsters level 29', topics + [H(3), H(1)], None, combatLevel=29)
    yield case('monsters level 30', topics + [H(3), H(1), H(1)], 4, combatLevel=30)
    # Money and security (security finishes Lumbridge diary task 0/17), each back to the topics.
    yield case('money', topics + [H(4), H(1), H(1), H(1)], 4)
    yield case('money begging', topics + [H(4), H(1), H(1)], 5)
    yield case('security', topics + [H(5), H(1), H(1), H(1)], 4)
    yield case('security diary', topics + [H(5), H(1), H(1)], 5)
    yield case('bank', topics + [H(6), H(1), H(1)], 4)
    yield case('topic out of range', topics + [H(9)], 3)
    # Staff: the bank moves to "More Options..." (skipPlayer: the topics of stage 100 at once), with the P-Mod room:
    # its answer, then end() and a second isStaff read before ModeratorZone.teleport.
    more = topics + [H(6)]
    yield case('staff topics', topics, 2, staff=True)
    yield case('staff more options', more, 3, staff=True)
    yield case('staff pmod', more + [H(3), H(1), H(1), H(1)], 6, staff=True)
    yield case('staff pmod answer', more + [H(3), H(1)], 4, staff=True)
    yield case('staff bank', more + [H(2), H(1), H(1)], 4, staff=True)
    yield case('staff go back', more + [H(4), H(2)], 4, staff=True)
    yield case('staff ironman more options', more, 3, staff=True, ironman='STANDARD')
    yield case('staff ironman pmod', more + [H(3), H(1), H(1)], None, staff=True, ironman='STANDARD')
    # Ironmen: de-ironing. Three warnings, yes/no, the check: a hardcore ironman is refused; otherwise the spell
    # (graphics 342 at the player's location and a plain dialogue) and the mode set to NONE.
    deiron = more + [H(3), H(1), H(1), H(1), H(1)]
    yield case('ironman more options', more, 3, ironman='STANDARD')
    yield case('deiron warnings', more + [H(3), H(1), H(1)], 4, ironman='STANDARD')
    yield case('deiron confirm', deiron, 8, ironman='STANDARD')
    yield case('deiron', deiron + [H(2)] + [H(1)] * 5, 9, ironman='STANDARD')
    yield case('deiron check', deiron + [H(2), H(1), H(1)], 11, ironman='STANDARD')
    yield case('deiron spell', deiron + [H(2), H(1), H(1), H(1)], 12, ironman='STANDARD')
    yield case('deiron done', deiron + [H(2), H(1), H(1), H(1), H(1)], 13, ironman='STANDARD')
    yield case('deiron ultimate', deiron + [H(2), H(1), H(1), H(1), H(1)], None, ironman='ULTIMATE')
    yield case('deiron hardcore', deiron + [H(2), H(1), H(1), H(1)], 11, ironman='HARDCORE')
    yield case('deiron changed mind', deiron + [H(3), H(1)], 9, ironman='STANDARD')
    yield case('deiron no location', deiron + [H(2), H(1), H(1), H(1)], 12, ironman='STANDARD', noLocation=True)
    yield case('ironman null mode', more + [H(3), H(1), H(1), H(1), H(1), H(2), H(1), H(1)], None, ironman=None)
    yield case('ironman bank', more + [H(2), H(1)], None, ironman='STANDARD')
    yield case('ironman go back', more + [H(4), H(3)], 4, ironman='STANDARD')
    # Lifecycle around the plugin: not registered, opened without an NPC (open's warning reads args[0]), closed.
    yield case('not registered', [TALK], 0)
    yield case('opened without npc', [REGISTER, {'op': 'openId', 'key': NPC}, H(1)], 1)
    yield case('closed then continue', start + [CLOSE, H(1)], None)
    yield case('registered only', [REGISTER], 0)
