package core.game.interaction

import core.game.component.Component
import core.game.node.entity.player.Player
import oracle.W

/** Adapter: `on(componentID, handler)` keeps the handler for the driver's "iface" operation. */
interface InterfaceListener {
    fun defineInterfaceListeners()
    fun on(componentID: Int, handler: (player: Player, component: Component, opcode: Int, buttonID: Int, slot: Int, itemID: Int) -> Boolean) {
        W.ifaceId = componentID
        W.iface = handler
    }
}
