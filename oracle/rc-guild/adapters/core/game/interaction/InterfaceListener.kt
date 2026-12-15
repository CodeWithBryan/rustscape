package core.game.interaction

import core.game.component.Component
import core.game.node.entity.player.Player
import oracle.W

/** Adapter: keeps the interface handlers a listener registers for the driver; each registration is recorded. */
interface InterfaceListener {
    fun defineInterfaceListeners()
    fun on(componentID: Int, handler: (player: Player, component: Component, opcode: Int, buttonID: Int, slot: Int, itemID: Int) -> Boolean) {
        W.register("iface.on", componentID)
        W.ifaceOn[componentID] = handler
    }
    fun onOpen(componentID: Int, handler: (player: Player, component: Component) -> Boolean) {
        W.register("iface.open", componentID)
        W.ifaceOpen[componentID] = handler
    }
    fun onClose(componentID: Int, handler: (player: Player, component: Component) -> Boolean) {
        W.register("iface.close", componentID)
        W.ifaceClose[componentID] = handler
    }
}
