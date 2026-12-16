package core.api
import core.game.node.entity.Entity
import core.game.node.entity.combat.ImpactHandler
import core.game.node.entity.player.Player
import core.game.node.entity.player.link.TeleportManager
import core.game.system.task.Pulse
import core.game.world.map.Location
import core.game.world.update.flag.context.Animation
// The ContentAPI members the sources call, each recorded.
fun sendMessage(player: Player, message: String) { oracle.W.emit("api_message", message) }
fun <T> animate(entity: Entity, anim: T, forced: Boolean = false) {
    // ContentAPI's own conversion: an Int is Animation(id).
    val animation = if (anim is Int) Animation(anim) else anim as Animation
    if (forced) entity.animator.forceAnimation(animation) else entity.animate(animation)
}
fun animationDuration(animation: Animation): Int {
    oracle.W.emit("duration", animation.id)
    return oracle.W.duration(animation.id)
}
fun teleport(entity: Entity, loc: Location, type: TeleportManager.TeleportType = TeleportManager.TeleportType.INSTANT): Boolean {
    oracle.W.emit("teleport", oracle.W.label(entity), oracle.W.loc(loc), type.name)
    return true
}
fun impact(entity: Entity, amount: Int, type: ImpactHandler.HitsplatType = ImpactHandler.HitsplatType.NORMAL) {
    oracle.W.emit("impact", oracle.W.label(entity), amount, type.name)
}
fun handleAutowalkDoor(entity: Entity?, door: core.game.node.scenery.Scenery?): Boolean {
    oracle.W.emit("autowalk_door", oracle.W.label(entity), door!!.id, oracle.W.loc(door.location))
    return true
}
fun lock(entity: Entity, duration: Int) { entity.lock(duration) }
fun unlock(entity: Entity) { entity.unlock() }
fun closeAllInterfaces(player: Player) { oracle.W.emit("close_all_interfaces", oracle.W.label(player)) }
@JvmOverloads fun hasRequirement(player: Player, quest: content.data.Quests, message: Boolean = true): Boolean {
    oracle.W.emit("has_requirement", quest.name, message)
    return oracle.W.quest(quest.name)
}
// The queued scripts are kept for the driver's "script" operation; the processor is not driven.
fun queueScript(entity: Entity, delay: Int = 1, strength: core.game.interaction.QueueStrength = core.game.interaction.QueueStrength.WEAK, persist: Boolean = false, script: (stage: Int) -> Boolean) {
    oracle.W.emit("queue_script", oracle.W.label(entity), delay, strength.name, persist, oracle.W.script(script))
}
fun delayScript(entity: Entity, ticks: Int): Boolean {
    oracle.W.emit("delay_script", oracle.W.label(entity), ticks)
    return false
}
fun stopExecuting(entity: Entity): Boolean {
    oracle.W.emit("stop_executing", oracle.W.label(entity))
    return true
}
fun submitWorldPulse(pulse: Pulse) { oracle.W.emit("world_pulse", oracle.W.keep(pulse)) }
// The listeners' ContentAPI members (StileShortcut and the grapples), each recorded.
fun forceMove(player: Player, start: Location, dest: Location, startArrive: Int, destArrive: Int, dir: core.game.world.map.Direction? = null, anim: Int = 819, callback: (() -> Unit)? = null) {
    oracle.W.emit("force_move", oracle.W.label(player), oracle.W.loc(start), oracle.W.loc(dest), startArrive, destArrive, dir?.name, anim, callback != null)
}
fun animationCycles(animation: Int): Int {
    oracle.W.emit("animation_cycles", animation)
    return oracle.W.cycles(animation)
}
fun inEquipment(player: Player, id: Int, amount: Int = 1): Boolean {
    oracle.W.emit("in_equipment", id, amount)
    return oracle.W.equipped(id)
}
fun anyInEquipment(player: Player, vararg ids: Int): Boolean {
    oracle.W.emit("any_in_equipment", oracle.W.ints(ids))
    return ids.any { oracle.W.equipped(it) }
}
fun hasLevelDyn(player: Player, skill: Int, level: Int): Boolean {
    oracle.W.emit("has_level_dyn", skill, level)
    return oracle.W.levelOf(skill) >= level
}
// ZoneBorders(swX, swY, neX, neY).insideBorder(entity): the box (min and max of each pair) at any plane, over the
// player's declared location.
fun inBorders(entity: Entity, swX: Int, swY: Int, neX: Int, neY: Int): Boolean {
    oracle.W.emit("in_borders", oracle.W.label(entity), swX, swY, neX, neY)
    val at = oracle.W.at()
    return minOf(swX, neX) <= at.x && minOf(swY, neY) <= at.y && maxOf(swX, neX) >= at.x && maxOf(swY, neY) >= at.y
}
fun forceWalk(entity: Entity, dest: Location, type: String) {
    oracle.W.emit("api_force_walk", oracle.W.label(entity), oracle.W.loc(dest), type)
}
fun sendDialogue(player: Player, message: String) { oracle.W.emit("api_dialogue", message) }
fun sendDialogueLines(player: Player, vararg message: String) { oracle.W.emit("dialogue_lines", oracle.W.list(*message)) }
fun replaceScenery(toReplace: core.game.node.scenery.Scenery, with: Int, forTicks: Int, loc: Location? = null) {
    oracle.W.emit("replace_scenery", toReplace.id, oracle.W.loc(toReplace.location), with, forTicks, oracle.W.loc(loc))
}
fun face(entity: Entity, toFace: core.game.node.Node, duration: Int = -1) {
    oracle.W.emit("api_face", oracle.W.label(entity), oracle.W.label(toFace), duration)
}
fun <A, G> visualize(entity: Entity, anim: A, gfx: G) {
    val g = gfx as core.game.world.update.flag.context.Graphics
    oracle.W.emit("visualize", oracle.W.label(entity), oracle.W.anim(anim as Animation), g.id, g.height)
}
fun getScenery(loc: Location): core.game.node.scenery.Scenery? {
    oracle.W.emit("get_scenery", oracle.W.loc(loc))
    val id = oracle.W.objectAt(loc) ?: return null
    return core.game.node.scenery.Scenery(id, loc)
}
fun closeOverlay(player: Player) { oracle.W.emit("close_overlay", oracle.W.label(player)) }
fun closeInterface(player: Player) { oracle.W.emit("close_interface", oracle.W.label(player)) }
// The pyramid's ContentAPI members, each recorded: the varps (getVarp answered from the case's "varps", else 0), the
// audio and the jingle.
fun getVarp(player: Player, varpIndex: Int): Int {
    oracle.W.emit("varp", varpIndex)
    return oracle.W.intEntry("varps", varpIndex, 0)
}
@JvmOverloads fun setVarp(player: Player, varpIndex: Int, value: Int, save: Boolean = false) { oracle.W.emit("set_varp", varpIndex, value, save) }
// The pyramid passes no location and the default radius.
@JvmOverloads fun playAudio(player: Player, id: Int, delay: Int = 0, loops: Int = 1, location: Location? = null, radius: Int = 8) {
    oracle.W.emit("audio", oracle.W.label(player), id, delay, loops)
}
fun playJingle(player: Player, jingleId: Int) { oracle.W.emit("jingle", jingleId) }
// The werewolf agility and skullball courses' ContentAPI members, each recorded and answered from the case.
// getLocalNPCs: the case's "locals" ([id, x, y, z] each), made once per case as NPCs labelled in creation order.
fun findLocalNPCs(location: Location, distance: Int): List<core.game.node.entity.npc.NPC> {
    oracle.W.emit("local_npcs", oracle.W.loc(location), distance)
    return oracle.W.locals()
}
fun findLocalNPCs(entity: Entity, ids: IntArray): List<core.game.node.entity.npc.NPC> {
    oracle.W.emit("local_npcs_ids", oracle.W.label(entity), oracle.W.ints(ids))
    return oracle.W.locals().filter { it.id in ids }
}
fun findLocalNPC(entity: Entity, id: Int): core.game.node.entity.npc.NPC? {
    oracle.W.emit("local_npc", oracle.W.label(entity), id)
    return oracle.W.locals().firstOrNull { it.id == id }
}
// sendChat(entity, message, delay): with a delay above -1 the original queues a SOFT script on the entity that chats.
fun sendChat(entity: Entity, message: String, delay: Int = -1) {
    oracle.W.emit("api_chat", oracle.W.label(entity), message, delay)
}
fun sendNPCDialogue(player: Player, npc: Int, msg: String, expr: core.game.dialogue.FacialExpression = core.game.dialogue.FacialExpression.NEUTRAL, hide: Boolean = false) {
    oracle.W.emit("npc_dialogue", npc, msg, expr.name, hide)
}
fun inInventory(player: Player, id: Int, amount: Int = 1): Boolean {
    oracle.W.emit("in_inventory", id, amount)
    return oracle.W.held(id) >= amount
}
fun <T> removeItem(player: Player, item: T): Boolean {
    val id = item as Int
    oracle.W.emit("remove_item", id)
    return oracle.W.held(id) >= 1
}
fun rewardXP(player: Player, skill: Int, amount: Double) { oracle.W.emit("reward_xp", skill, oracle.W.bits(amount)) }
fun getDynLevel(entity: Entity, skill: Int): Int {
    oracle.W.emit("dyn_level", skill)
    return oracle.W.levelOf(skill)
}
fun produceGroundItem(owner: Player?, id: Int, amount: Int, location: Location): core.game.node.item.GroundItem {
    oracle.W.emit("ground_item", oracle.W.label(owner), id, amount, oracle.W.loc(location))
    return core.game.node.item.GroundItem(core.game.node.item.Item(id), location, owner)
}
fun spawnProjectile(source: Location, dest: Location, projectile: Int, startHeight: Int, endHeight: Int, delay: Int, speed: Int, angle: Int) {
    oracle.W.emit("projectile_at", oracle.W.loc(source), oracle.W.loc(dest), projectile, startHeight, endHeight, delay, speed, angle)
}
fun registerHintIcon(player: Player, location: Location, height: Int) {
    oracle.W.emit("hint_icon_at", oracle.W.loc(location), height)
}
fun registerHintIcon(player: Player, node: core.game.node.Node) {
    oracle.W.emit("hint_icon", oracle.W.node(node))
}
fun clearHintIcon(player: Player) { oracle.W.emit("clear_hint_icon") }
// The attribute store: what setAttribute put this case (the case's "store" for the player first), by entity.
fun <T> getAttribute(entity: Entity, attribute: String, default: T): T {
    oracle.W.emit("api_attribute", oracle.W.label(entity), attribute)
    @Suppress("UNCHECKED_CAST")
    return (oracle.W.stored(entity, attribute) ?: default) as T
}
fun <T> setAttribute(entity: Entity, attribute: String, value: T) {
    oracle.W.emit("api_set_attribute", oracle.W.label(entity), attribute, oracle.W.value(value))
    oracle.W.store(entity, attribute, value)
}
fun removeAttribute(entity: Entity, attribute: String) {
    oracle.W.emit("api_remove_attribute", oracle.W.label(entity), attribute)
    oracle.W.unstore(entity, attribute)
}
fun animateScenery(obj: core.game.node.scenery.Scenery, animationId: Int) {
    oracle.W.emit("animate_scenery", obj.id, oracle.W.loc(obj.location), animationId)
}
fun getRegionBorders(regionId: Int): core.game.world.map.zone.ZoneBorders = core.game.world.map.zone.ZoneBorders.forRegion(regionId)
fun setInterfaceText(player: Player, string: String, iface: Int, child: Int) { oracle.W.emit("interface_text", string, iface, child) }
fun openInterface(player: Player, id: Int) { oracle.W.emit("open_interface", id) }
// BrimhavenUtils' ContentAPI members: the logout listeners (the original's bodies: the player's map, whose put and
// remove are recorded) and location (pinned: Location.create).
fun registerLogoutListener(player: Player, key: String, handler: (p: Player) -> Unit) {
    player.logoutListeners[key] = handler
}
fun clearLogoutListener(player: Player, key: String) {
    player.logoutListeners.remove(key)
}
fun location(x: Int, y: Int, z: Int): Location {
    return Location.create(x, y, z)
}
// YanilleAgilityDungeonListeners' chest: applyPoison and addItemOrDrop, each recorded as one call.
fun applyPoison(entity: Entity, source: Entity, severity: Int) {
    oracle.W.emit("apply_poison", oracle.W.label(entity), oracle.W.label(source), severity)
}
@JvmOverloads fun addItemOrDrop(player: Player, id: Int, amount: Int = 1) {
    oracle.W.emit("add_item_or_drop", id, amount)
}
