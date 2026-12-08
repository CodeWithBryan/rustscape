package core.game.interaction

import core.game.node.Node
import core.game.node.entity.player.Player
import oracle.W
import org.json.simple.JSONArray

/** Adapter: the registrations the content makes, recorded with their ids; each handler is kept under its key. */
interface ContentInterface

interface InteractionListener : ContentInterface {
    fun defineListeners()

    fun on(ids: IntArray, type: IntType, vararg option: String, handler: (player: Player, node: Node) -> Boolean) {
        W.emit("listen.on", ints(ids), type.name, strings(option))
        for (id in ids) for (o in option) W.handlers["on:" + type.name + ":" + id + ":" + o.lowercase()] = handler
    }

    fun on(id: Int, type: IntType, vararg option: String, handler: (player: Player, node: Node) -> Boolean) {
        W.emit("listen.on", ints(intArrayOf(id)), type.name, strings(option))
        for (o in option) W.handlers["on:" + type.name + ":" + id + ":" + o.lowercase()] = handler
    }

    fun on(type: IntType, vararg option: String, handler: (player: Player, node: Node) -> Boolean) {
        W.emit("listen.onType", type.name, strings(option))
        for (o in option) W.handlers["onType:" + type.name + ":" + o.lowercase()] = handler
    }

    fun onUseWith(type: IntType, used: IntArray, vararg with: Int, handler: (player: Player, used: Node, with: Node) -> Boolean) {
        W.emit("listen.useWith", type.name, ints(used), ints(with))
        for (u in used) for (w in with) W.handlers["use:" + type.name + ":" + u + ":" + w] = handler
    }

    fun onEquip(ids: IntArray, handler: (player: Player, node: Node) -> Boolean) {
        W.emit("listen.equip", ints(ids))
        for (id in ids) W.handlers["equip:" + id] = handler
    }

    fun onUnequip(ids: IntArray, handler: (player: Player, node: Node) -> Boolean) {
        W.emit("listen.unequip", ints(ids))
        for (id in ids) W.handlers["unequip:" + id] = handler
    }
}

@Suppress("UNCHECKED_CAST")
private fun ints(ids: IntArray): JSONArray {
    val a = JSONArray()
    for (i in ids) a.add(i)
    return a
}

@Suppress("UNCHECKED_CAST")
private fun strings(options: Array<out String>): JSONArray {
    val a = JSONArray()
    for (o in options) a.add(o)
    return a
}
