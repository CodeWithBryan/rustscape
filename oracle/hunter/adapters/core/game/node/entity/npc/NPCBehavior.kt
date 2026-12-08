package core.game.node.entity.npc

import core.api.ContentInterface
import core.game.node.entity.Entity
import core.game.node.entity.combat.CombatStyle
import core.game.node.item.Item
import core.game.world.map.path.ClipMaskSupplier

/**
 * Adapter: NPCBehavior's id map (forId, register) and the hooks the impling behaviours override, with the
 * original's defaults; the combat, pathfinder and swing handler hooks are not driven.
 */
open class NPCBehavior(vararg val ids: Int = intArrayOf()) : ContentInterface {
    companion object {
        private val idMap = HashMap<Int, NPCBehavior>()
        private val defaultBehavior = NPCBehavior()

        @JvmStatic fun forId(id: Int): NPCBehavior {
            return idMap[id] ?: defaultBehavior
        }
        @JvmStatic fun register(ids: IntArray, behavior: NPCBehavior) {
            ids.forEach { idMap[it] = behavior }
        }
        /** The oracle's reset between cases. */
        @JvmStatic fun clear() { idMap.clear() }
        @JvmStatic fun isDefault(behavior: NPCBehavior) = behavior === defaultBehavior
    }

    open fun tick(self: NPC): Boolean { return true }
    open fun onCreation(self: NPC) {}
    open fun onRespawn(self: NPC) {}
    open fun onDeathFinished(self: NPC, killer: Entity) {}
    open fun onDropTableRolled(self: NPC, killer: Entity, drops: ArrayList<Item>) {}
    open fun canBeAttackedBy(self: NPC, attacker: Entity, style: CombatStyle, shouldSendMessage: Boolean): Boolean { return true }
    open fun getClippingSupplier(self: NPC): ClipMaskSupplier? { return null }
}
