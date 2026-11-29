package core.game.interaction;
import core.game.node.Node;
import core.game.node.entity.Entity;
import core.game.system.task.Pulse;
import core.game.world.map.Location;
// MovementPulse(mover, destination): its constructor only, the destination recorded by the pulse manager's run.
public abstract class MovementPulse extends Pulse {
    public final Location destination;
    public MovementPulse(Entity mover, Node destination) {
        super(1, mover, destination);
        this.destination = (Location) destination;
    }
}
