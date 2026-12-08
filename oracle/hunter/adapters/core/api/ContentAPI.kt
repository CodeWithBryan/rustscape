@file:JvmName("ContentAPIKt")
package core.api

import core.game.node.entity.Entity
import core.game.node.entity.player.Player
import core.game.node.entity.player.link.TeleportManager
import core.game.world.map.Location
import oracle.W

/** Adapter: records the call. */
@JvmOverloads
fun playAudio(player: Player, id: Int, delay: Int = 0, loops: Int = 1, location: Location? = null, radius: Int = 8) {
    W.emit("audio", id, delay, loops, W.loc(location), radius)
}

/** Adapter: records the call (a varbit of the player). */
@JvmOverloads
fun getVarp(player: Player, varpIndex: Int): Int { W.emit("getVarp", varpIndex); return 0 }
fun setVarp(player: Player, varpIndex: Int, value: Int, save: Boolean = false) { W.emit("varp", varpIndex, value, save) }
fun setVarbit(player: Player, varbitId: Int, value: Int, save: Boolean = false) { W.emit("varbit", varbitId, value, save) }

/** Adapter: records the call (splitLines(message, 86) of the short texts the cases send is the text itself). */
fun sendMessage(player: Player, message: String) { W.emit("apiMessage", message) }

/** Adapter: the original's body, entity.lock(duration). */
fun lock(entity: Entity, duration: Int) { entity.lock(duration) }

/** Adapter: records the call. */
fun log(origin: Class<*>, type: core.tools.Log, message: String) { W.emit("log", type.name, message) }

/** Adapter: the original's body. */
fun getStatLevel(entity: Entity, skill: Int): Int = entity.skills.getStaticLevel(skill)

/** Adapter: records the call; the teleport is not covered. */
@JvmOverloads
fun teleport(entity: Entity, loc: Location, type: TeleportManager.TeleportType = TeleportManager.TeleportType.INSTANT): Boolean {
    W.emit("teleportNpc", W.label(entity), W.loc(loc), type.name)
    return true
}

/** Adapter: the declared answer. */
@JvmOverloads
fun getPathableRandomLocalCoordinate(target: Entity, radius: Int, center: Location, maxAttempts: Int = 3): Location {
    W.emit("pathableRandom", W.label(target), radius, W.loc(center), maxAttempts)
    return W.npcLocation(target, "random")
}

/** Adapter: records the call. */
fun <G> sendGraphics(gfx: G, location: Location) { W.emit("sendGraphics", gfx, W.loc(location)) }

/** Adapter: an Item or an id removed from the declared inventory (the original's casts). */
@JvmOverloads
fun <T> removeItem(player: Player, item: T, container: Container = Container.INVENTORY): Boolean {
    item ?: return false
    val it = when (item) {
        is core.game.node.item.Item -> item
        is Int -> core.game.node.item.Item(item)
        else -> throw IllegalStateException("Invalid value passed for item")
    }
    W.emit("removeItem", container.name)
    return W.remove(it)
}

/** Adapter: records the call; the declared inventory takes the item (the ground drop is not covered). */
@JvmOverloads
fun addItemOrDrop(player: Player, id: Int, amount: Int = 1) {
    W.emit("addItemOrDrop", id, amount)
    W.add(core.game.node.item.Item(id, amount))
}

/** Adapter: the original's body. */
fun removeAttribute(entity: Entity, attribute: String) {
    entity.removeAttribute(attribute.replace("/save:", ""))
}

/** Adapter: records the call and takes every unit of the id from the declared container (inventory or equipment). */
@JvmOverloads
fun <T> removeAll(player: Player, item: T, container: Container = Container.INVENTORY): Boolean {
    item ?: return false
    val it = when (item) {
        is core.game.node.item.Item -> item.id
        is Int -> item
        else -> throw IllegalStateException("Invalid value passed as item")
    }
    return W.removeAll(it, container.name)
}

/** Adapter: records the call (the world pulse that hides and clears the NPC is the host's). */
fun poofClear(npc: core.game.node.entity.npc.NPC) { W.emit("poofClear", W.label(npc)) }

/** Adapter: records the call. */
fun setInterfaceText(player: Player, string: String, iface: Int, child: Int) { W.emit("interfaceText", string, iface, child) }

/** Adapter: records the call. */
fun openInterface(player: Player, id: Int) { W.emit("openInterface", id) }

/** Adapter: records the call (no delay is given by the impling classes). */
@JvmOverloads
fun sendChat(entity: Entity, message: String, delay: Int = -1) { W.emit("chat", W.label(entity), message, delay) }

/** Adapter: the declared tick, recorded. */
fun getWorldTicks(): Int { W.emit("worldTicks"); return W.number("ticks") }

/** Adapter: recorded; the entity's attribute map. */
fun <T> getAttribute(entity: Entity, attribute: String, default: T): T {
    val v = entity.getAttribute(attribute.replace("/save:", ""), default)
    W.emit("getAttribute", W.label(entity), attribute, W.json(v))
    return v
}

/** Adapter: recorded; the entity's attribute map. */
fun <T> setAttribute(entity: Entity, attribute: String, value: T) {
    W.emit("setAttribute", W.label(entity), attribute, W.json(value))
    entity.setAttribute(attribute.replace("/save:", ""), value)
}
