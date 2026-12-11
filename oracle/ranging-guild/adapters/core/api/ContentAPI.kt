@file:JvmName("ContentAPIKt")
package core.api

import core.game.node.entity.player.Player
import oracle.W

/** Adapter: the varp write recorded. */
@JvmOverloads
fun setVarp(player: Player, varpIndex: Int, value: Int, save: Boolean = false) {
    W.emit("setVarp", varpIndex, value, save)
}
