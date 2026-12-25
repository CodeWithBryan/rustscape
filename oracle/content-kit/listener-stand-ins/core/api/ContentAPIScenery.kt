// ContentAPI members Death Plateau's listener and door file call (docs/death-plateau.md): getScenery(x, y, z), a
// recording stand-in ("getScenery" with the coordinates, answering the case world's scenery node at that location or
// null: the original asks RegionManager), and produceGroundItem(owner, id, amount, location), the original text over
// the kit's GroundItemManager.create. Not a port of RegionManager or GroundItemManager.
package core.api

import core.game.node.entity.player.Player
import core.game.node.item.GroundItem
import core.game.node.item.GroundItemManager
import core.game.node.item.Item
import core.game.node.scenery.Scenery
import core.game.world.map.Location
import oracle.Rec

fun getScenery(x: Int, y: Int, z: Int): Scenery? {
    Rec.emit("getScenery", x, y, z)
    return oracle.Oracle.Listen.sceneryAt(x, y, z)
}

/* ORIGINAL_METHOD core/api/ContentAPI.kt :: fun produceGroundItem(owner: Player?, id: Int, amount: Int, location: Location) : GroundItem { */
