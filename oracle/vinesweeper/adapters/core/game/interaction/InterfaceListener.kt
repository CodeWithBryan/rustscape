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
}
