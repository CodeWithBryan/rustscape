package core.game.world.map
import kotlin.math.*
// The original LocationHash packing, constructors, coordinate properties, create, getDistance, getDelta, equals,
// hashCode, toString, transform(x, y, z) and transform(dir, steps).
class Location(var hash: LocationHash) : core.game.node.Node(null, null) {
    /* LOCATION_CONSTRUCTORS */
    /* LOCATION_COPY_CONSTRUCTOR */

    /* LOCATION_PROPERTIES */

    companion object {
        /* LOCATION_CREATE */
        /* LOCATION_CREATE_COPY */
        /* LOCATION_DISTANCE */
        /* LOCATION_DELTA */
    }

    /* LOCATION_INSTANCE_DISTANCE */

    /* LOCATION_EQUALS */
    /* LOCATION_HASHCODE */
    /* LOCATION_TOSTRING */

    // withinDistance(other, dist) (the original's body; its default distance is not used here).
    fun withinDistance(other: Location, dist: Int): Boolean {
        if (other.z != z) return false
        return getDistance(this, other) <= dist
    }

    /* LOCATION_SURROUNDING */

    /* LOCATION_TRANSFORM */
    /* LOCATION_TRANSFORM_DIRECTION */

    /* LOCATION_HASH */
}
