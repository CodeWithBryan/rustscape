package core.game.world.map

/** Adapter: a tile; toString, equals and fromString are the original's bodies. */
class Location @JvmOverloads constructor(val x: Int, val y: Int, val z: Int = 0) {
    fun transform(dir: Direction, steps: Int): Location = Location(x + dir.stepX * steps, y + dir.stepY * steps, z)
    override fun toString(): String = "[$x, $y, $z]"
    override fun hashCode(): Int = (z shl 30) or (x shl 15) or y
    override fun equals(other: Any?): Boolean = other is Location && other.x == x && other.y == y && other.z == z

    companion object {
        @JvmStatic fun create(x: Int, y: Int, z: Int): Location = Location(x, y, z)

        @JvmStatic fun fromString(locString: String): Location {
            val coordinates = locString.removeSurrounding("[", "]").split(",").map { it.trim().toInt() }
            return create(coordinates[0], coordinates[1], coordinates[2])
        }
    }
}
