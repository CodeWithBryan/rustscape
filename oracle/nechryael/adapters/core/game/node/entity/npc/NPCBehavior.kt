package core.game.node.entity.npc

import core.game.node.entity.Entity
import core.game.node.entity.combat.BattleState
import core.game.node.entity.combat.CombatStyle

/** The NPCBehavior members the two behaviours override (the defaults are never reached here). */
open class NPCBehavior(vararg val ids: Int = intArrayOf()) {
    open fun tick(self: NPC): Boolean { return true }
    open fun afterDamageReceived(self: NPC, attacker: Entity, state: BattleState) {}
    open fun onRemoval(self: NPC) {}
    open fun onCreation(self: NPC) {}
    open fun canBeAttackedBy(self: NPC, attacker: Entity, style: CombatStyle, shouldSendMessage: Boolean): Boolean { return true }
    open fun shouldIgnoreMultiRestrictions(self: NPC, victim: Entity): Boolean { return false }
}
