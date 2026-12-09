// Recording ContentAPI members the brewing classes call (core/api/ContentAPI.kt). Every member records its call and
// answers from the case's declared state: the inventory ("inventory", id -> amount: inInventory compares, removeItem
// takes when enough is held, addItem adds unless "full"), varbits ("varbits"), getDynLevel (the case's "cooking"),
// attributes, getScenery (the case's "scenery" by "x,y,z"), delayScript (false) and stopExecuting (true).
// queueScript keeps its script for the case's "script" operations; getOrStartTimer and registerTimer keep timers for
// its "run", "kelda", "save" and "state" operations (beforeRegister and onRegister run, as TimerManager.registerTimer
// runs them). Not ports of the members.
package core.api

import core.game.interaction.QueueStrength
import core.game.node.Node
import core.game.node.entity.Entity
import core.game.node.entity.player.Player
import core.game.node.item.Item
import core.game.node.scenery.Scenery
import core.game.system.timer.RSTimer
import core.game.world.map.Direction
import core.game.world.map.Location
import core.game.world.update.flag.context.Animation
import oracle.W

fun sendMessage(player: Player, message: String) { W.emit("message", message) }
fun sendDialogue(player: Player, message: String) { W.emit("dialogue", message) }
fun inInventory(player: Player, id: Int, amount: Int = 1): Boolean {
    W.emit("inInventory", id, amount)
    return W.held(id) >= amount
}
fun <T> removeItem(player: Player, item: T, container: Container = Container.INVENTORY): Boolean {
    item ?: return false
    val it = when (item) {
        is Item -> item
        is Int -> Item(item)
        else -> throw IllegalStateException("Invalid value passed as item")
    }
    W.emit("removeItem", it.id, it.amount, container.name)
    return W.take(it.id, it.amount)
}
fun addItem(player: Player, id: Int, amount: Int = 1, container: Container = Container.INVENTORY): Boolean {
    W.emit("addItem", id, amount, container.name)
    return W.give(id, amount)
}
fun getDynLevel(entity: Entity, skill: Int): Int {
    W.emit("dynLevel", skill)
    return (W.state["cooking"] as Number).toInt()
}
fun rewardXP(player: Player, skill: Int, amount: Double) { W.emit("rewardXP", skill, W.bits(amount)) }
fun lock(entity: Entity, duration: Int) { W.emit("lock", duration) }
fun unlock(entity: Entity) { W.emit("unlock") }
fun <T> animate(entity: Entity, anim: T, forced: Boolean = false) {
    val id = when (anim) { is Int -> anim; is Animation -> anim.id; else -> throw IllegalStateException("anim") }
    W.emit("animate", id, forced)
}
fun stopWalk(entity: Entity) { W.emit("stopWalk") }
fun getVarbit(player: Player, varbitId: Int): Int {
    W.emit("getVarbit", varbitId)
    return W.varbit(varbitId)
}
fun setVarbit(player: Player, varbitId: Int, value: Int, save: Boolean = false) {
    W.emit("setVarbit", varbitId, value, save)
    W.setVarbit(varbitId, value)
}
fun queueScript(entity: Entity, delay: Int = 1, strength: QueueStrength = QueueStrength.WEAK, persist: Boolean = false, script: (stage: Int) -> Boolean) {
    W.emit("queueScript", delay, strength.name, persist)
    W.scripts.add(script)
}
fun delayScript(entity: Entity, ticks: Int): Boolean { W.emit("delayScript", ticks); return false }
fun stopExecuting(entity: Entity): Boolean { W.emit("stopExecuting"); return true }
fun registerTimer(entity: Entity, timer: RSTimer?) {
    if (timer == null) return
    W.emit("registerTimer", timer.identifier)
    timer.beforeRegister(entity)
    W.timers.add(timer)
    timer.onRegister(entity)
}
inline fun <reified T : RSTimer> getOrStartTimer(entity: Entity, vararg args: Any): T {
    for (t in W.timers) if (t is T) return t
    W.emit("startTimer", T::class.java.simpleName)
    val timer = T::class.java.getDeclaredConstructor().newInstance()
    registerTimer(entity, timer)
    return timer
}
fun <T> getAttribute(entity: Entity, attribute: String, default: T): T {
    W.emit("getAttribute", attribute, default)
    @Suppress("UNCHECKED_CAST")
    return (W.attributes[attribute.replace("/save:", "")] ?: default) as T
}
fun <T> setAttribute(entity: Entity, attribute: String, value: T) {
    W.emit("setAttribute", attribute, value)
    W.attributes[attribute.replace("/save:", "")] = value
}
fun removeAttribute(entity: Entity, attribute: String) {
    W.emit("removeAttribute", attribute)
    W.attributes.remove(attribute.replace("/save:", ""))
}
fun forceWalk(entity: Entity, dest: Location, type: String) { W.emit("forceWalk", dest.list(), type) }
fun face(entity: Entity, toFace: Node, duration: Int = -1) { W.emit("face", (toFace as Location).list(), duration) }
fun forceMove(player: Player, start: Location, dest: Location, startArrive: Int, destArrive: Int, dir: Direction? = null, anim: Int = 819, callback: (() -> Unit)? = null) {
    W.emit("forceMove", start.list(), dest.list(), startArrive, destArrive, dir == null, anim, callback == null)
}
fun <G> sendGraphics(gfx: G, location: Location) { W.emit("graphics", gfx, location.list()) }
fun getScenery(loc: Location): Scenery? {
    W.emit("getScenery", loc.list())
    val id = W.scenery(loc) ?: return null
    return Scenery(id, loc)
}
fun replaceScenery(toReplace: Scenery, with: Int, forTicks: Int, loc: Location? = null) {
    W.emit("replaceScenery", toReplace.id, toReplace.location.list(), with, forTicks, loc == null)
}
fun replaceSlot(player: Player, slot: Int, item: Item, currentItem: Item? = null, container: Container = Container.INVENTORY): Item? {
    W.emit("replaceSlot", slot, item.id, currentItem?.id, container.name)
    return currentItem
}
fun playAudio(player: Player, id: Int, delay: Int = 0, loops: Int = 1, location: Location? = null, radius: Int = 8) {
    W.emit("audio", id, delay, loops, location == null, radius)
}
