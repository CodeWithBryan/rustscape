package core.game.interaction

import core.game.component.Component
import core.game.node.entity.player.Player
import oracle.W

/** Adapter: keeps what a listener registers, by interface, for the driver. */
interface InterfaceListener {
    fun defineInterfaceListeners()
    fun on(componentID: Int, handler: (player: Player, component: Component, opcode: Int, buttonID: Int, slot: Int, itemID: Int) -> Boolean) {
        W.ifaceOn[componentID] = handler
    }
    fun onOpen(componentID: Int, handler: (player: Player, component: Component) -> Boolean) {
        W.ifaceOpen[componentID] = handler
    }
}
