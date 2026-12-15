package core.game.world.map

import kotlin.math.sqrt

/** Adapter: a tile; the derived members the minigame reads are the original's bodies. */
class Location @JvmOverloads constructor(val x: Int, val y: Int, val z: Int = 0) {
    override fun toString(): String = "[$x, $y, $z]"
    override fun hashCode(): Int = (z shl 30) or (x shl 15) or y
    override fun equals(other: Any?): Boolean = other is Location && other.x == x && other.y == y && other.z == z

    fun transform(dx: Int, dy: Int, dz: Int): Location = Location(x + dx, y + dy, z + dz)
    fun getDistance(other: Location): Double = getDistance(this, other)

    val regionId: Int get() = (x shr 6 shl 8) or (y shr 6)
    val region: Region get() = RegionManager.forId(regionId)
    val localX: Int get() = x and 63
    val localY: Int get() = y and 63
    val chunkX: Int get() = localX shr 3
    val chunkY: Int get() = localY shr 3
    val chunkOffsetX: Int get() = localX and 7
    val chunkOffsetY: Int get() = localY and 7
    val chunk: RegionChunk get() = region.chunks[chunkX][chunkY][z]

    companion object {
        @JvmStatic fun create(x: Int, y: Int, z: Int): Location = Location(x, y, z)
        @JvmStatic fun create(x: Int, y: Int): Location = Location(x, y, 0)
        @JvmStatic fun getDistance(first: Location, second: Location): Double {
            val xDiff: Int = first.x - second.x
            val yDiff: Int = first.y - second.y
            return sqrt((xDiff * xDiff + yDiff * yDiff).toDouble())
        }
    }
}
