package core.game.interaction;

import core.game.node.Node;
import core.game.node.entity.Entity;

/** Adapter: MovementPulse(mover, destination, flag) records its target; the driver runs pulse() on arrival. */
public abstract class MovementPulse extends core.game.system.task.Pulse {
    public final Node movementDestination;
    public final DestinationFlag movementFlag;
    public MovementPulse(Entity mover, Node destination, DestinationFlag destinationFlag) {
        this.movementDestination = destination;
        this.movementFlag = destinationFlag;
    }
}
