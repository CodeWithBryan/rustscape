package core.game.interaction;

import core.game.node.Node;
import core.game.node.entity.Entity;
import core.game.system.task.Pulse;
import core.game.world.map.path.Pathfinder;

/** Adapter: a movement pulse's destination and whether it is SMART. */
public abstract class MovementPulse extends Pulse {
    public final Node destination;
    public final boolean smart;
    public MovementPulse(Entity mover, Node destination) { this.destination = destination; this.smart = false; }
    public MovementPulse(Entity mover, Node destination, Pathfinder finder) { this.destination = destination; this.smart = finder == Pathfinder.SMART; }
}
