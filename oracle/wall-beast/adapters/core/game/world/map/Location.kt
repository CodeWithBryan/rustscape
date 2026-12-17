package core.game.world.map

import core.game.node.Node
import kotlin.math.sqrt

/** Location's coordinates and getDistance (the original body of Location.kt). */
class Location(val x: Int, val y: Int, val z: Int) : Node {
    companion object {
        @JvmStatic fun getDistance(first: Location, second: Location): Double {
            val xDiff: Int = first.x - second.x
            val yDiff: Int = first.y - second.y
            return sqrt((xDiff * xDiff + yDiff * yDiff).toDouble())
        }
    }
}
