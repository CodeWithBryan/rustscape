package core.game.interaction

import core.game.component.Component
import core.game.node.entity.player.Player
import oracle.W

/** Adapter: keeps what an interface listener registers for the driver. */
interface InterfaceListener {
    fun defineInterfaceListeners()
    fun on(componentID: Int, handler: (player: Player, component: Component, opcode: Int, buttonID: Int, slot: Int, itemID: Int) -> Boolean) {
        W.emit("ifaceOn", componentID)
        W.ifaceButtons[componentID] = handler
    }
    fun onOpen(componentID: Int, handler: (player: Player, component: Component) -> Boolean) {
        W.emit("ifaceOpen", componentID)
        W.ifaceOpens[componentID] = handler
    }
    fun onClose(componentID: Int, handler: (player: Player, component: Component) -> Boolean) {
        W.emit("ifaceClose", componentID)
        W.ifaceCloses[componentID] = handler
    }
}
