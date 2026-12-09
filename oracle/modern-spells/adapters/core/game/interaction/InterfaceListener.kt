package core.game.interaction

import core.game.component.Component
import core.game.node.entity.player.Player

/** Adapter: each registration is recorded and its handler kept for the driver (NPCContactInterface's three). */
interface InterfaceListener {
    fun defineInterfaceListeners()
    fun on(componentID: Int, handler: (player: Player, component: Component, opcode: Int, buttonID: Int, slot: Int, itemID: Int) -> Boolean) {
        oracle.W.ifaceRegistered("on", componentID)
        oracle.W.ifaceButton = handler
    }
    fun onOpen(componentID: Int, handler: (player: Player, component: Component) -> Boolean) {
        oracle.W.ifaceRegistered("onOpen", componentID)
        oracle.W.ifaceOpen = handler
    }
    fun onClose(componentID: Int, handler: (player: Player, component: Component) -> Boolean) {
        oracle.W.ifaceRegistered("onClose", componentID)
        oracle.W.ifaceClose = handler
    }
}
