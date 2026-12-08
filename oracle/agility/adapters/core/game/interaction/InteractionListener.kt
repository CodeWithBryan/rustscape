package core.game.interaction

import core.game.node.Node
import core.game.node.entity.Entity
import core.game.node.entity.player.Player
import core.game.world.map.Location

/** Adapter: each registration the agility listeners make is recorded, its handler kept for the driver. */
interface InteractionListener {
    val NPC get() = IntType.NPC
    val SCENERY get() = IntType.SCENERY
    fun defineDestinationOverrides() {}
    fun on(id: Int, type: IntType, vararg option: String, handler: (player: Player, node: Node) -> Boolean) {
        oracle.W.listen("on", this, type.name, intArrayOf(id), option, handler)
    }
    fun on(ids: IntArray, type: IntType, vararg option: String, handler: (player: Player, node: Node) -> Boolean) {
        oracle.W.listen("on_ids", this, type.name, ids, option, handler)
    }
    fun setDest(type: IntType, ids: IntArray, vararg options: String, handler: (Entity, Node) -> Location) {
        oracle.W.listen("dest_ids", this, type.name, ids, options, handler)
    }
    fun flagInstant() {
        val name = this::class.java.name
        oracle.W.emit("flag_instant", name)
    }
    fun defineListeners()
}
