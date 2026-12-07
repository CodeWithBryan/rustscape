package core.game.node.entity.npc

import core.game.node.entity.Entity
import core.game.node.entity.combat.BattleState

/** Adapter: the hooks the slayer behaviours override. */
open class NPCBehavior(vararg val ids: Int) {
    open fun tick(self: NPC): Boolean = true
    open fun beforeDamageReceived(self: NPC, attacker: Entity, state: BattleState) {}
}
