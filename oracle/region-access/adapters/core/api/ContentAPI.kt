@file:JvmName("ContentAPIKt")
package core.api

import core.game.node.entity.Entity
import core.game.node.scenery.Scenery
import oracle.W

/** Adapter: records the call; the door's walk is DoorActionHandler's, not covered here. */
fun handleAutowalkDoor(entity: Entity?, door: Scenery?): Boolean {
    W.emit("autowalk", door!!.id, W.tile(door.location))
    return true
}

/** Adapter: records the audio id, delay and loops (the packet is not covered here). */
@JvmOverloads
fun playAudio(player: core.game.node.entity.player.Player, id: Int, delay: Int = 0, loops: Int = 1) {
    W.emit("playAudio", id, delay, loops)
}

/** Adapter: recorded (KeldagrimPlugin.kt's BlastFurnaceDoorDialogue; not reached by this corpus). */
fun sendDialogue(player: core.game.node.entity.player.Player, message: String) {
    W.emit("sendDialogue", message)
}

/** Adapter: ContentAPI's removeItem body for an Item or an Int in the inventory (the other containers are not reached). */
fun <T> removeItem(player: core.game.node.entity.player.Player, item: T, container: Container = Container.INVENTORY): Boolean {
    item ?: return false
    val it = when (item) {
        is core.game.node.item.Item -> item
        is Int -> core.game.node.item.Item(item)
        else -> throw IllegalStateException("Invalid value passed for item")
    }
    return when (container) {
        Container.INVENTORY -> player.inventory.remove(it)
        Container.EQUIPMENT -> player.equipment.remove(it)
        else -> throw IllegalStateException("container not covered")
    }
}

/** Adapter: ContentAPI's inInventory body. */
@JvmOverloads
fun inInventory(player: core.game.node.entity.player.Player, id: Int, amount: Int = 1): Boolean {
    return player.inventory.contains(id, amount)
}

/** Adapter: recorded with the whole message (its splitLines(message, 86) is the native host's). */
fun sendMessage(player: core.game.node.entity.player.Player, message: String) {
    W.emit("sendMessage", message)
}

/** Adapter: recorded with the whole message and the expression's animation (its splitLines is the native host's). */
@JvmOverloads
fun sendNPCDialogue(player: core.game.node.entity.player.Player, npc: Int, msg: String,
                    expr: core.game.dialogue.FacialExpression = core.game.dialogue.FacialExpression.NEUTRAL, hide: Boolean = false) {
    W.emit("sendNPCDialogue", npc, msg, expr.animationId, hide)
}

/** Adapter: recorded with its arguments (the movement itself is the ForceMove port's). */
@JvmOverloads
fun forceMove(player: core.game.node.entity.player.Player, start: core.game.world.map.Location, dest: core.game.world.map.Location,
              startArrive: Int, destArrive: Int, dir: core.game.world.map.Direction? = null, anim: Int = 819, callback: (() -> Unit)? = null) {
    W.emit("forceMoveApi", W.tile(start), W.tile(dest), startArrive, destArrive, dir?.name, anim, callback != null)
}

/** Adapter: recorded (DoorActionHandler.handleDoor is the door port's). */
fun handleDoor(entity: Entity, door: Scenery) {
    W.emit("handleDoor", door.id, W.tile(door.location))
}

/** Adapter: recorded with the quest's name; answered by the case's "requirement" flag (QuestReq is the quest port's). */
@JvmOverloads
fun hasRequirement(player: core.game.node.entity.player.Player, quest: content.data.Quests, message: Boolean = true): Boolean {
    W.emit("hasRequirement", quest.name, message)
    return W.flag("requirement")
}

/** Adapter: recorded (the varp map and its packet are the variables port's). */
@JvmOverloads
fun setVarp(player: core.game.node.entity.player.Player, varpIndex: Int, value: Int, save: Boolean = false) {
    W.emit("setVarp", varpIndex, value, save)
}

/** Adapter: recorded (the music packet is not covered). */
fun playJingle(player: core.game.node.entity.player.Player, jingleId: Int) {
    W.emit("playJingle", jingleId)
}

/** Adapter: recorded with its key; the handler is kept for the driver's logout op. */
fun registerLogoutListener(player: core.game.node.entity.player.Player, key: String, handler: (p: core.game.node.entity.player.Player) -> Unit) {
    W.emit("registerLogoutListener", key)
    W.logoutListeners[key] = handler
}

/** Adapter: recorded with its key. */
fun clearLogoutListener(player: core.game.node.entity.player.Player, key: String) {
    W.emit("clearLogoutListener", key)
    W.logoutListeners.remove(key)
}

/** The original's body: the entity's getAttribute (GameAttributes reads a "/save:" key stripped). */
fun <T> getAttribute(entity: Entity, attribute: String, default: T): T {
    return (entity as core.game.node.entity.player.Player).getAttribute(attribute, default)
}

/** The original's body: the entity's setAttribute. */
fun <T> setAttribute(entity: Entity, attribute: String, value: T) {
    (entity as core.game.node.entity.player.Player).setAttribute(attribute, value)
}

/** The original's body: the packet dispatch's sendInterfaceConfig (recorded). */
fun setComponentVisibility(player: core.game.node.entity.player.Player, iface: Int, child: Int, hide: Boolean) {
    player.packetDispatch.sendInterfaceConfig(iface, child, hide)
}

/** The original's body: the interpreter's sendOptions (recorded). */
fun sendDialogueOptions(player: core.game.node.entity.player.Player, title: String, vararg options: String) {
    player.dialogueInterpreter.sendOptions(title, *options)
}

/** The original's body: the world pulser's submit (recorded, kept for the driver). */
fun submitWorldPulse(pulse: core.game.system.task.Pulse) {
    core.game.world.GameWorld.Pulser.submit(pulse)
}

/** The original's body: entity.lock(duration) (recorded). */
fun lock(entity: Entity, duration: Int) {
    entity.lock(duration)
}

/** The original's body: entity.unlock() (recorded). */
fun unlock(entity: Entity) {
    entity.unlock()
}

/** The original's body: the interface manager's open(Component(id)) (recorded). */
fun openInterface(player: core.game.node.entity.player.Player, id: Int) {
    player.interfaceManager.open(core.game.component.Component(id))
}

/** The original's body: the interface manager's close() (recorded). */
fun closeInterface(player: core.game.node.entity.player.Player) {
    player.interfaceManager.close()
}

/** The original's INSTANT branch: the teleport location set (recorded as Properties.setTeleportLocation is). */
fun teleport(entity: Entity, loc: core.game.world.map.Location): Boolean {
    W.emit("teleport", W.tile(loc))
    return true
}
