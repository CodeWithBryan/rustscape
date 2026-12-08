package core.game.node.entity.npc
// NPCBehavior's hooks SkullballBehavior overrides, with the original defaults (the driver calls them).
open class NPCBehavior(vararg val ids: Int) {
    open fun tick(self: NPC): Boolean = true
    open fun onRemoval(self: NPC) {}
}
