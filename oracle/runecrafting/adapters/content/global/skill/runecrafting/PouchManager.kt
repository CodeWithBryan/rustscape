package content.global.skill.runecrafting

import core.game.node.entity.player.Player
import oracle.W

/** Adapter: the pouch manager's calls, recorded (the pouches are not covered by this corpus yet). */
class PouchManager(val player: Player) {
    fun addToPouch(pouchId: Int, amount: Int, essence: Int): Boolean {
        W.emit("pouchFill", pouchId, amount, essence)
        return true
    }
    fun withdrawFromPouch(pouchId: Int) { W.emit("pouchEmpty", pouchId) }
    fun checkAmount(pouchId: Int) { W.emit("pouchCheck", pouchId) }
}
