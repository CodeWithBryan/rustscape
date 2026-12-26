package core.game.interaction

import core.game.node.Node
import core.game.node.entity.player.Player
import oracle.W

/**
 * Adapter: the registrations the classes make, recorded with the handler's lambda class and kept under its key
 * ("on:<id>:<option>", "use:<used>:<with>"). The registry itself is world::interaction_listeners' (its own corpus);
 * its duplicate checks are kept here (InteractionListeners.add's `validate`: an option already defined for the id
 * and type, a use-with pair already in use either way round), throwing IllegalStateException with the original's
 * text, the existing handler named by its lambda label. Not a port.
 */
interface InteractionListener {
    fun defineListeners()
    fun defineDestinationOverrides() {}

    private fun label(f: Any) = f.javaClass.name.substringAfterLast('.')
    private fun addOn(id: Int, type: IntType, opt: String, handler: Any) {
        val key = "$id:${type.name}:${opt.lowercase()}"
        W.registered[key]?.let { throw IllegalStateException("$opt for $id with type ${type.name} already defined! Existing use: [class $it]") }
        W.registered[key] = label(handler)
        W.handlers["on:$id:${opt.lowercase()}"] = handler
    }
    private fun addUse(used: Int, with: Int, type: IntType, handler: Any) {
        val key = "$used:$with:${type.name}"
        val alt = "$with:$used:${type.name}"
        (W.registered[key] ?: W.registered[alt])?.let { throw IllegalStateException("Usewith using $used with $with for type ${type.name} already in use: [class $it") }
        W.registered[key] = label(handler)
        W.handlers["use:$used:$with"] = handler
    }

    fun on(id: Int, type: IntType, vararg option: String, handler: (player: Player, node: Node) -> Boolean) {
        W.emit("on", W.list(id), type.name, W.list(*option), label(handler))
        for (o in option) addOn(id, type, o, handler)
    }
    fun on(ids: IntArray, type: IntType, vararg option: String, handler: (player: Player, node: Node) -> Boolean) {
        W.emit("on", W.list(*ids.toTypedArray()), type.name, W.list(*option), label(handler))
        for (id in ids) for (o in option) addOn(id, type, o, handler)
    }
    fun onUseWith(type: IntType, used: Int, vararg with: Int, handler: (player: Player, used: Node, with: Node) -> Boolean) {
        W.emit("onUseWith", type.name, W.list(used), W.list(*with.toTypedArray()), label(handler))
        for (w in with) addUse(used, w, type, handler)
    }
    fun onUseWith(type: IntType, used: IntArray, vararg with: Int, handler: (player: Player, used: Node, with: Node) -> Boolean) {
        W.emit("onUseWith", type.name, W.list(*used.toTypedArray()), W.list(*with.toTypedArray()), label(handler))
        for (u in used) for (w in with) addUse(u, w, type, handler)
    }
}
