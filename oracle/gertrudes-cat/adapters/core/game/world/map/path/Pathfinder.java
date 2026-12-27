package core.game.world.map.path;
import core.game.node.entity.Entity;
import core.game.world.map.Location;
import oracle.W;
/** Adapter: Pathfinder.find(mover, destination), recorded (path finding has its own corpus). */
public final class Pathfinder {
    public static Path find(Entity mover, Location destination) {
        W.emit("pathFind", mover.who(), W.loc(destination));
        return new Path();
    }
}
