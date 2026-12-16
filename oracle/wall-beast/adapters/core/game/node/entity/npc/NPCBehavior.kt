package core.game.node.entity.npc

import core.game.node.entity.Entity

/** The NPCBehavior members WallBeastBehavior overrides (the defaults are never reached here). */
open class NPCBehavior(vararg val ids: Int = intArrayOf()) {
    open fun onCreation(self: NPC) {}
    open fun onDeathFinished(self: NPC, killer: Entity) {}
}
