package core.game.world.map.path;
import core.game.node.entity.Entity;
import core.game.world.map.Location;
import oracle.W;
/** Adapter: Pathfinder.find(mover, destination), recorded; its path's walk recorded. */
public final class Pathfinder {
    public static Path find(Entity mover, Location destination) {
        W.emit("find", W.tile(destination));
        return new Path();
    }
}
