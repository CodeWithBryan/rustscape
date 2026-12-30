package core.game.world.map.path;
import core.game.node.entity.Entity;
/** Adapter: walk is recorded. */
public final class Path {
    public void walk(Entity entity) { oracle.W.emit("pathWalk", oracle.W.label(entity)); }
}
