package core.game.world.map.path;
import core.game.node.entity.Entity;
import core.game.world.map.Location;
import oracle.W;
// Pathfinder.find(entity, destination): recorded; the path walks to the destination.
public final class Pathfinder {
    public static Path find(Location start, Location destination) {
        W.emit("find_path_from", start.getX(), start.getY(), start.getZ(), destination.getX(), destination.getY(), destination.getZ());
        return new Path(new int[] { destination.getX(), destination.getY(), destination.getZ() });
    }
    public static Path find(Entity entity, Location destination) {
        W.emit("find_path", W.key(entity), destination.getX(), destination.getY(), destination.getZ());
        return new Path(new int[] { destination.getX(), destination.getY(), destination.getZ() });
    }
}
