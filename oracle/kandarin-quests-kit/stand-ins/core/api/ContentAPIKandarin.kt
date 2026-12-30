// Compile-only stand-ins for the ContentAPI members the Kandarin quests' queued scripts name (GolrieDialogueFile's
// junk search and thanks): the quest kit's queueScript records the queue and never runs the body, so none is called;
// each throws if it ever is. A file no other build has (oracle/kandarin-quests-kit). Not a port of ContentAPI.
package core.api

import core.game.node.entity.Entity
import core.game.node.entity.npc.NPC

fun findNPC(id: Int): NPC? { throw IllegalStateException("findNPC is compile-only here") }
fun lock(entity: Entity, duration: Int) { throw IllegalStateException("lock is compile-only here") }
fun delayScript(entity: Entity, ticks: Int): Boolean { throw IllegalStateException("delayScript is compile-only here") }
