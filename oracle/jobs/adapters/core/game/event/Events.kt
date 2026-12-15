package core.game.event

import core.game.node.entity.Entity
import core.game.node.entity.npc.NPC
import content.global.activity.jobs.JobType

/** Adapter: the event classes and the hook interface the jobs use (Events.kt's and EventHook.kt's). Not a port. */
interface Event
interface EventHook<T : Event> {
    fun process(entity: Entity, event: T)
}
data class NPCKillEvent(val npc: NPC) : Event
data class BoneBuryEvent(val boneId: Int) : Event
data class JobAssignmentEvent(val jobType: JobType, val employerNpc: NPC) : Event
