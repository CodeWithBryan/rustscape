// The ContentAPI member Death Plateau's listener and door file call (docs/death-plateau.md): getScenery(x, y, z), a
// recording stand-in ("getScenery" with the coordinates, answering the case world's scenery node at that location or
// null: the original asks RegionManager). Not a port of RegionManager.
package core.api

import core.game.node.scenery.Scenery
import oracle.Rec

fun getScenery(x: Int, y: Int, z: Int): Scenery? {
    Rec.emit("getScenery", x, y, z)
    return oracle.Oracle.Listen.sceneryAt(x, y, z)
}
