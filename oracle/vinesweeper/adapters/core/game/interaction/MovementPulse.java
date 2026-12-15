package core.game.interaction;

import core.game.node.Node;
import core.game.node.entity.Entity;
import core.game.system.task.Pulse;
import oracle.W;

/** Adapter: a movement pulse's construction recorded; the driver calls pulse() on arrival. */
public abstract class MovementPulse extends Pulse {
    public MovementPulse(Entity mover, Node destination, DestinationFlag flag) {
        W.emit("movementPulse", mover.name, W.loc(destination.getLocation()));
    }
}
