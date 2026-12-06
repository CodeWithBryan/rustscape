package core.game.event

import core.game.node.entity.npc.NPC

/** Adapter: the pinned NPCKillEvent. */
data class NPCKillEvent(val npc: NPC) : Event
