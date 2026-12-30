package core.game.world.map.path;
import core.game.node.entity.Entity;
import core.game.world.map.Location;
/** Adapter: find is recorded with the mover and the destination (a null mover fails, as the original's location read). */
public final class Pathfinder {
    public static Path find(Entity mover, Location destination) {
        if (mover == null) throw new NullPointerException();
        oracle.W.emit("pathFind", oracle.W.label(mover), destination.getX(), destination.getY(), destination.getZ());
        return new Path();
    }
}
