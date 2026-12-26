package core.game.world.map.path;
import core.game.node.entity.Entity;
import oracle.W;
/** Adapter: a found path; walk(mover) recorded. */
public final class Path {
    public void walk(Entity mover) { W.emit("pathWalk", mover.who()); }
}
