package core.game.world.map

/** Adapter: a tile; toString and equals are the original's bodies. */
class Location @JvmOverloads constructor(val x: Int, val y: Int, val z: Int = 0) {
    override fun toString(): String = "[$x, $y, $z]"
    override fun hashCode(): Int = (z shl 30) or (x shl 15) or y
    override fun equals(other: Any?): Boolean = other is Location && other.x == x && other.y == y && other.z == z

    companion object {
        @JvmStatic fun create(x: Int, y: Int, z: Int): Location = Location(x, y, z)
    }
}
