@file:JvmName("ContentAPIKt")
package core.api

import core.game.node.entity.Entity
import core.game.node.entity.player.Player
import core.game.node.scenery.Scenery
import oracle.W

/** Adapter: the ContentAPI functions the classes call, recorded. */
fun playAudio(player: Player, id: Int) { W.emit("playAudio", player.idx.toLong(), id) }
fun setVarp(player: Player, varpIndex: Int, value: Int) { W.emit("setVarp", player.idx.toLong(), varpIndex, value) }
fun registerLogoutListener(player: Player, key: String, handler: (p: Player) -> Unit) { player.logoutListeners[key] = handler }
fun clearLogoutListener(player: Player, key: String) { player.logoutListeners.remove(key) }
fun handleAutowalkDoor(entity: Entity?, door: Scenery?): Boolean {
    W.emit("autowalkDoor", W.entity(entity), door!!.json())
    return true
}
fun handleDoor(player: Player, door: Scenery) { W.emit("handleDoor", player.idx.toLong(), door.json()) }
