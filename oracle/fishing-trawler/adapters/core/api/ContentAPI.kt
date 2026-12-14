// Adapter: the ContentAPI members the trawler classes call (core/api/ContentAPI.kt). Each records its call and answers
// from the case: addItem's BANK answer is false when the player's "bankFull" is set; the logout listeners are kept by
// key for the driver's "logout" operation. Not ports of the members.
package core.api

import core.game.node.entity.Entity
import core.game.node.entity.player.Player
import core.game.node.item.Item
import core.game.world.map.zone.ZoneBorders
import core.tools.Log
import oracle.W

enum class Container { INVENTORY, BANK, EQUIPMENT }

fun setVarp(player: Player, varpIndex: Int, value: Int, save: Boolean = false) {
    W.emit("varp", player.name, varpIndex, value, save)
}
fun registerLogoutListener(player: Player, key: String, handler: (p: Player) -> Unit) {
    W.emit("logoutListener", player.name, key)
    player.logout[key] = handler
}
fun clearLogoutListener(player: Player, key: String) {
    W.emit("clearLogoutListener", player.name, key)
    player.logout.remove(key)
}
fun lockInteractions(entity: Entity, duration: Int) {
    entity.locks.lockInteractions(duration)
}
fun getRegionBorders(regionId: Int): ZoneBorders = ZoneBorders.forRegion(regionId)
fun addItem(player: Player, id: Int, amount: Int = 1, container: Container = Container.INVENTORY): Boolean {
    val ok = !(container == Container.BANK && player.bankFull)
    W.emit("addItem", player.name, id, amount, container.name, ok)
    return ok
}
fun addItemOrDrop(player: Player, id: Int, amount: Int = 1) {
    W.emit("addItemOrDrop", player.name, id, amount)
}
fun log(origin: Class<*>, type: Log, message: String) {
    W.emit("log", origin.simpleName, type.name, message)
}
fun Int.asItem(): Item = Item(this)
