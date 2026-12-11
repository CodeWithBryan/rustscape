package core.game.world.map.path;
import core.game.node.entity.Entity;
import core.game.world.map.Location;
import oracle.W;
/** Adapter: find(...).walk(entity) recorded. */
public final class Pathfinder {
    public static Path find(Location from, Location to) { return new Path(from, to); }
    public static final class Path {
        private final Location from, to;
        Path(Location from, Location to) { this.from = from; this.to = to; }
        public void walk(Entity e) { W.emit("walk", W.entity(e), from.json(), to.json()); }
    }
}
