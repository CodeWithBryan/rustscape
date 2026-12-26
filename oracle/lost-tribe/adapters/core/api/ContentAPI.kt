package core.api

import core.game.node.Node
import core.game.node.entity.Entity
import core.game.node.entity.player.Player
import core.game.world.update.flag.context.Animation
import oracle.W

// Adapter: the ContentAPI members the classes call, each recorded with its arguments. Not a port.
fun setVarbit(player: Player, varbitId: Int, value: Int, save: Boolean = false) = W.emit("setVarbit", varbitId, value, save)
fun addItemOrDrop(player: Player, id: Int, amount: Int = 1) = W.emit("addItemOrDrop", id, amount)
fun storeBookInHouse(player: Player, node: Node): Boolean { W.emit("storeBook", node.id); return W.flag("storeBook") }
fun playJingle(player: Player, id: Int) = W.emit("jingle", id)
fun <T> animate(entity: Entity, anim: T, forced: Boolean = false) =
    W.emit("cs.animate", W.name(entity), if (anim is Animation) anim.id else anim as Int, forced)
fun face(entity: Entity, toFace: Node, duration: Int = -1) = W.emit("cs.face", W.name(entity), W.loc(toFace.location), duration)
