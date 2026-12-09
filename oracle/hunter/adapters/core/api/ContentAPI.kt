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
    if (container == Container.BANK) return W.bankRemove(it.id, it.amount)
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

/** Adapter: records the call (the force movement's script and masks are the host's). */
fun forceMove(player: Player, start: Location, dest: Location, startArrive: Int, destArrive: Int, dir: core.game.world.map.Direction? = null, anim: Int = 819, callback: (() -> Unit)? = null) {
    W.emit("forceMove", W.loc(start), W.loc(dest), startArrive, destArrive, dir?.name, anim, callback != null)
}

/** Adapter: the original's body (Pulser.submit). */
fun submitWorldPulse(pulse: core.game.system.task.Pulse) { core.game.world.GameWorld.Pulser.submit(pulse) }

/** Adapter: the original's body (entity.pulseManager.run(pulse)). */
fun submitIndividualPulse(entity: Entity, pulse: core.game.system.task.Pulse) { entity.pulseManager.run(pulse) }

/** Adapter: records the call (the chunk's AnimateObjectUpdateFlag is the host's). */
fun animateScenery(obj: core.game.node.scenery.Scenery, animationId: Int) { W.emit("animateScenery", obj.serial, animationId) }

/** Adapter: the original's bodies. */
fun getAnimation(id: Int): core.game.world.update.flag.context.Animation = core.game.world.update.flag.context.Animation(id)
fun animationDuration(animation: core.game.world.update.flag.context.Animation): Int = animation.definition.durationTicks

/** Adapter: the original's body (a new Scenery, then SceneryBuilder.add). */
fun addScenery(sceneryId: Int, location: Location, rotation: Int = 0, type: Int = 22): core.game.node.scenery.Scenery {
    val scenery = core.game.node.scenery.Scenery(sceneryId, location, type, rotation)
    core.game.node.scenery.SceneryBuilder.add(scenery)
    return scenery
}

/** Adapter: the original's body (SceneryBuilder.remove). */
fun removeScenery(scenery: core.game.node.scenery.Scenery) { core.game.node.scenery.SceneryBuilder.remove(scenery) }

/** Adapter: records the call (Repository.sendNews(message, 12, "CC6600")). */
fun sendNews(message: String) { W.emit("news", message) }

/** Adapter: records the call (the dialogue's splitLines is the host's). */
fun sendDialogue(player: Player, message: String) { W.emit("apiDialogue", message) }

/** Adapter: the original's body (player.inventory.contains(id, amount)). */
fun inInventory(player: Player, id: Int, amount: Int = 1): Boolean = player.inventory.contains(id, amount)

/** Adapter: the original's body for duration -1 (an Entity faced). */
fun face(entity: Entity, toFace: core.game.node.Node, duration: Int = -1) {
    if (toFace is Entity) entity.face(toFace) else throw IllegalStateException("face of a " + toFace.javaClass.simpleName)
}

/** Adapter: the original's body. */
fun resetFace(entity: Entity) {
    entity.face(null)
    entity.faceLocation(entity.location)
}

/** Adapter: the original's body (the animator's animate, or forceAnimation). */
fun <T> animate(entity: Entity, anim: T, forced: Boolean = false) {
    val animation = when (anim) {
        is Int -> core.game.world.update.flag.context.Animation(anim)
        is core.game.world.update.flag.context.Animation -> anim
        else -> throw IllegalStateException("Invalid value passed for anim")
    }
    if (forced) entity.animator.forceAnimation(animation) else entity.animator.animate(animation)
}

/** Adapter: records the call (the original splits the message into lines). */
@JvmOverloads
fun sendNPCDialogue(player: Player, npc: Int, msg: String, expr: core.game.dialogue.FacialExpression = core.game.dialogue.FacialExpression.NEUTRAL, hide: Boolean = false) {
    W.emit("npcDialogue", npc, msg, expr.name, hide)
}

/** Adapter: the case's "notes" map a noted id to its unnoted one; any other item is its own. */
fun unnote(item: core.game.node.item.Item): core.game.node.item.Item {
    val notes = W.state["notes"] as org.json.simple.JSONObject?
    val unnoted = notes?.get(item.id.toString()) as Number?
    W.emit("unnote", item.id, unnoted?.toInt())
    return if (unnoted == null) item else core.game.node.item.Item(unnoted.toInt(), item.amount, item.charge)
}

/** Adapter: the inventory and the bank are the case's (the bank recorded, "bankFull" refusing). */
@JvmOverloads
fun addItem(player: Player, id: Int, amount: Int = 1, container: Container = Container.INVENTORY): Boolean {
    return when (container) {
        Container.BANK -> W.bankAdd(id, amount)
        Container.INVENTORY -> { W.add(core.game.node.item.Item(id, amount)); true }
        else -> throw IllegalStateException("container " + container.name)
    }
}

/** Adapter: the declared inventory's amount, recorded. */
fun amountInInventory(player: Player, id: Int): Int { W.emit("amount", id); return W.held(id) }

/** Adapter: records the call. */
fun closeInterface(player: Player) { W.emit("closeInterface") }

/** Adapter: records the dialogue (its class, a labeller file's box) and the arguments (an NPC's id). */
fun openDialogue(player: Player, dialogue: Any, vararg args: Any) {
    val a = org.json.simple.JSONArray()
    for (arg in args) a.add(if (arg is core.game.node.entity.npc.NPC) "npc:" + arg.id else W.json(arg))
    val box = try { dialogue.javaClass.getMethod("getBox").invoke(dialogue) } catch (e: NoSuchMethodException) { null }
    W.emit("openDialogue", dialogue.javaClass.simpleName, box, a)
}
