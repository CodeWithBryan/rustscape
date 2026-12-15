package core.api

import content.region.fremennik.diary.FremennikAchievementDiary
import core.game.diary.DiaryLevel
import core.game.interaction.QueueStrength
import core.game.node.Node
import core.game.node.entity.Entity
import core.game.node.entity.player.Player
import core.game.node.entity.player.link.diary.DiaryType
import core.game.node.item.Item
import core.game.node.scenery.Scenery
import core.game.world.map.Location
import core.game.world.update.flag.context.Animation
import oracle.W

/**
 * Adapter: the ContentAPI members PyreSiteListener calls. Reads (inInventory, anyInInventory, amountInInventory,
 * getAttribute) answer the case's state unrecorded; every effect is recorded. removeItemsIfPlayerHasEnough,
 * anyInInventory and face keep the original's bodies. Not a port.
 */
fun sendDialogue(player: Player, message: String) = W.emit("sendDialogue", player.name, message)

fun sendMessage(player: Player, message: String) = W.emit("message", player.name, message)

fun inInventory(player: Player, id: Int, amount: Int = 1): Boolean = (player.held[id] ?: 0) >= amount

fun anyInInventory(player: Player, vararg ids: Int): Boolean = ids.any { id -> inInventory(player, id) }

fun amountInInventory(player: Player, id: Int): Int = player.held[id] ?: 0

fun <T> removeItem(player: Player, item: T): Boolean {
    val it = item as Item
    val have = player.held[it.id] ?: 0
    val ok = have >= it.amount
    if (ok) player.held[it.id] = have - it.amount
    W.emit("removeItem", player.name, it.id, it.amount, ok)
    return ok
}

fun removeItemsIfPlayerHasEnough(player: Player, vararg items: Item): Boolean {
    for (item in items) {
        if (amountInInventory(player, item.id) >= 1) continue
        return false
    }
    for (item in items) {
        if (removeItem(player, item)) continue
        return false
    }
    return true
}

fun addItemOrDrop(player: Player, id: Int, amount: Int = 1) {
    player.held[id] = (player.held[id] ?: 0) + amount
    W.emit("addItemOrDrop", player.name, id, amount)
}

@Suppress("UNCHECKED_CAST")
fun <T> getAttribute(entity: Entity, attribute: String, default: T): T =
    (entity.attributes[attribute] ?: default) as T

fun <T> setAttribute(entity: Entity, attribute: String, value: T) {
    entity.attributes[attribute] = value
    W.emit("setAttribute", W.name(entity), attribute, if (value is Int) value else W.name(value))
}

fun removeAttribute(entity: Entity, attribute: String) {
    entity.attributes.remove(attribute)
    W.emit("removeAttribute", W.name(entity), attribute)
}

fun queueScript(entity: Entity, delay: Int = 1, strength: QueueStrength = QueueStrength.WEAK, persist: Boolean = false, script: (stage: Int) -> Boolean) {
    W.emit("queueScript", W.name(entity), delay, strength.name, persist, script.javaClass.name.substringAfterLast('.'))
    W.scripts[W.name(entity) as String] = script
}

fun delayScript(entity: Entity, ticks: Int): Boolean {
    W.emit("delayScript", W.name(entity), ticks)
    return false
}

fun stopExecuting(entity: Entity): Boolean {
    W.emit("stopExecuting", W.name(entity))
    return true
}

fun lock(entity: Entity, duration: Int) = W.emit("lock", W.name(entity), duration)

fun unlock(entity: Entity) = W.emit("unlock", W.name(entity))

fun face(entity: Entity, toFace: Node, duration: Int = -1) {
    if (duration == -1) {
        when (toFace) {
            is Location -> entity.faceLocation(toFace)
            is Entity -> entity.face(toFace)
        }
    } else {
        W.emit("faceTemporary", W.name(entity), duration)
    }
}

fun <T> animate(entity: Entity, anim: T, forced: Boolean = false) {
    val animation = when (anim) {
        is Int -> Animation(anim)
        is Animation -> anim
        else -> throw IllegalStateException("Invalid value passed for anim")
    }
    W.emit("animate", W.name(entity), animation.id, forced)
}

fun resetAnimator(player: Player) = W.emit("resetAnimator", player.name)

fun rewardXP(player: Player, skill: Int, amount: Double) = W.emit("rewardXP", player.name, skill, amount)

fun finishTask(player: Player, diary: DiaryType, level: DiaryLevel, task: Int) =
    W.emit("finishTask", player.name, diary.name, level.name, task)

fun sendNews(message: String) = W.emit("sendNews", message)

fun getScenery(loc: Location): Scenery? {
    val id = W.sceneryAt(loc)
    W.emit("getScenery", W.loc(loc), id)
    return if (id == null) null else Scenery(id, loc, 10, 0)
}
