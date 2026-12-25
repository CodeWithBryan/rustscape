// Recording stand-in for the InteractionListeners registry, for the listener kit (oracle/content-kit/listener.py):
// every member the unchanged InteractionListener.kt calls, with the original's signatures. Each records the
// registration as it was called ("listen.<member>" with its arguments and the handler's label, "L<n>" by the first
// registration of that function object) and stores the handler under the original's key, so a case can fire it
// (oracle/content-kit/listener-ops, listener-helpers/Listen.java). Not a port of InteractionListeners: the registry, its duplicate checks and its run paths are
// ported and checked by interaction-listeners-oracle; the live world registers a port's registrations there.
// Wildcards, interaction metadata and instant classes are not in the kit yet: they fail the case loudly.
package core.game.interaction

import core.game.node.Node
import core.game.node.entity.Entity
import core.game.node.entity.player.Player
import core.game.world.map.Location
import oracle.Oracle.Listen
import oracle.Rec

object InteractionListeners {
    val instantClasses: HashSet<String>
        get() = throw AssertionError("the listener kit has no instant classes yet (flagInstant)")

    private fun opts(option: Array<out String>): List<Any?> = option.map { Rec.units(it) }
    private fun ids(ids: IntArray): List<Int> = ids.toList()

    @JvmStatic
    fun add(id: Int, type: Int, option: Array<out String>, method: (Player, Node) -> Boolean) {
        Rec.emit("listen.add", id, type, opts(option), Listen.label(method))
        for (opt in option) Listen.on("$id:$type:${Listen.lower(opt)}", method)
    }

    @JvmStatic
    fun add(ids: IntArray, type: Int, option: Array<out String>, method: (Player, Node) -> Boolean) {
        Rec.emit("listen.addIds", ids(ids), type, opts(option), Listen.label(method))
        for (id in ids) for (opt in option) Listen.on("$id:$type:${Listen.lower(opt)}", method)
    }

    @JvmStatic
    fun add(option: String, type: Int, method: (Player, Node) -> Boolean) {
        Rec.emit("listen.addOption", Rec.units(option), type, Listen.label(method))
        Listen.on("$type:${Listen.lower(option)}", method)
    }

    @JvmStatic
    fun add(options: Array<out String>, type: Int, method: (Player, Node) -> Boolean) {
        Rec.emit("listen.addOptions", opts(options), type, Listen.label(method))
        for (opt in options) Listen.on("$type:${Listen.lower(opt)}", method)
    }

    @JvmStatic
    fun add(type: Int, used: Int, with: IntArray, method: (Player, Node, Node) -> Boolean) {
        Rec.emit("listen.addUse", type, used, ids(with), Listen.label(method))
        for (w in with) Listen.use("$used:$w:$type", method)
    }

    @JvmStatic
    fun add(type: Int, used: IntArray, with: IntArray, handler: (Player, Node, Node) -> Boolean) {
        Rec.emit("listen.addUses", type, ids(used), ids(with), Listen.label(handler))
        for (u in used) for (w in with) Listen.use("$u:$w:$type", handler)
    }

    @JvmStatic
    fun add(type: Int, with: IntArray, handler: (Player, Node, Node) -> Boolean) {
        Rec.emit("listen.addUseAny", type, ids(with), Listen.label(handler))
        for (w in with) Listen.use("$w:$type", handler)
    }

    @JvmStatic
    fun addWildcard(type: Int, predicate: (used: Int, with: Int) -> Boolean, handler: (player: Player, used: Node, with: Node) -> Boolean) {
        throw AssertionError("the listener kit has no use-with wildcards yet (onUseWithWildcard)")
    }

    @JvmStatic
    fun addEquip(id: Int, method: (Player, Node) -> Boolean) {
        Rec.emit("listen.addEquip", id, Listen.label(method))
        Listen.on("equip:$id", method)
    }

    @JvmStatic
    fun addUnequip(id: Int, method: (Player, Node) -> Boolean) {
        Rec.emit("listen.addUnequip", id, Listen.label(method))
        Listen.on("unequip:$id", method)
    }

    @JvmStatic
    fun addDestOverride(type: Int, id: Int, method: (Entity, Node) -> Location) {
        Rec.emit("listen.dest", type, id, Listen.label(method))
        Listen.dest("$type:$id", method)
    }

    @JvmStatic
    fun addDestOverrides(type: Int, options: Array<out String>, method: (Entity, Node) -> Location) {
        Rec.emit("listen.destOptions", type, opts(options), Listen.label(method))
        for (opt in options) Listen.dest("$type:${Listen.lower(opt)}", method)
    }

    @JvmStatic
    fun addDestOverrides(type: Int, ids: IntArray, options: Array<out String>, method: (Entity, Node) -> Location) {
        Rec.emit("listen.destIds", type, ids(ids), opts(options), Listen.label(method))
        for (id in ids) for (opt in options) Listen.dest("$type:$id:${Listen.lower(opt)}", method)
    }

    // InteractionListeners.run(id, type, option, player, node) called by content (IOUNoteDialogueFile reads the
    // combination): recorded "listen.run" with the id, the type's ordinal and the option, then the handler the harness's
    // lookup finds (Listen.find, as `interact`) invoked with the player and the node, as the original's ITEM branch does
    // (no movement); false when none is registered. The original's weak scripts, interaction lock, "interact:option"
    // attribute and InteractionEvent are not modelled; another type fails the case loudly.
    @JvmStatic
    fun run(id: Int, type: IntType, option: String, player: Player, node: Node): Boolean {
        Rec.emit("listen.run", id, type.ordinal, Rec.units(option))
        if (type != IntType.ITEM) throw AssertionError("the listener kit runs only ITEM listeners from content")
        val method = Listen.find(type.ordinal, id, option) ?: return false
        method.invoke(player, node)
        return true
    }

    fun addMetadata(ids: IntArray, type: IntType, options: Array<out String>, metadata: InteractionListener.InteractionMetadata) {
        throw AssertionError("the listener kit has no interaction metadata yet (defineInteraction)")
    }

    fun addGenericMetadata(options: Array<out String>, type: IntType, metadata: InteractionListener.InteractionMetadata) {
        throw AssertionError("the listener kit has no interaction metadata yet (defineInteraction)")
    }
}
