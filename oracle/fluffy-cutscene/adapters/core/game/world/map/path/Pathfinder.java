package core.game.world.map.path;
import core.game.node.entity.Entity;
import core.game.world.map.Location;
/** Adapter: find is recorded; the path's walk too (pathfinding has its own corpus). */
public final class Pathfinder {
    public static Path find(Entity mover, Location l) { oracle.W.emit("pathFind", oracle.W.label(mover), l.getX(), l.getY(), l.getZ()); return new Path(); }
}
