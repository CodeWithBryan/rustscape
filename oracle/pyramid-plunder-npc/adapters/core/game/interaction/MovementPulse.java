package core.game.interaction;

import core.game.node.Node;
import core.game.node.entity.Entity;
import core.game.world.map.path.Pathfinder;

/** Adapter: the mover, its destination and the path finder, recorded when the pulse manager runs it. */
public abstract class MovementPulse {
    public final Entity mover;
    public final Node destination;
    public final Pathfinder finder;

    public MovementPulse(Entity mover, Node destination, Pathfinder finder) {
        this.mover = mover;
        this.destination = destination;
        this.finder = finder;
    }

    public abstract boolean pulse();
}
