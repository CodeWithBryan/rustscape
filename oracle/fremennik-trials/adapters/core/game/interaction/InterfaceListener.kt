package core.game.interaction

import core.game.component.Component
import core.game.node.entity.player.Player
import oracle.W

/** Adapter: an InterfaceListener's registrations, recorded with the lambda class and kept for the driver. Not a port. */
interface InterfaceListener {
    fun defineInterfaceListeners()

    private fun label(f: Any) = f.javaClass.name.substringAfterLast('.')

    fun on(componentID: Int, handler: (player: Player, component: Component, opcode: Int, buttonID: Int, slot: Int, itemID: Int) -> Boolean) {
        W.emit("ifaceOn", componentID, label(handler))
        W.iface["button:$componentID"] = handler
    }
    fun onOpen(componentID: Int, handler: (player: Player, component: Component) -> Boolean) {
        W.emit("ifaceOnOpen", componentID, label(handler))
        W.iface["open:$componentID"] = handler
    }
    fun onClose(componentID: Int, handler: (player: Player, component: Component) -> Boolean) {
        W.emit("ifaceOnClose", componentID, label(handler))
        W.iface["close:$componentID"] = handler
    }
}
