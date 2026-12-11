package core.game.world.map.path;
import core.game.node.Node;
import core.game.node.entity.Entity;
import oracle.W;
/** find(mover, destination) is recorded; a null destination throws on its location, as the original does. */
public final class Pathfinder {
    public static Path find(Entity mover, Node destination) {
        if (destination == null) throw new NullPointerException();
        W.emit("find", "@" + mover.key, "@" + destination.key);
        return new Path();
    }
}
