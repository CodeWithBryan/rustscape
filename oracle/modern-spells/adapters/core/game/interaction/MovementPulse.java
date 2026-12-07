package core.game.interaction;
import core.game.node.Node;
import core.game.node.entity.Entity;
import core.game.system.task.Pulse;
import core.game.world.map.path.Pathfinder;
import oracle.W;
/** Adapter: the walk itself is not covered; a base update records one step and answers false. */
public abstract class MovementPulse extends Pulse {
    public static final MovementPulse WALKING = new MovementPulse(null, null, null) { @Override public boolean pulse() { return true; } };
    public MovementPulse(Entity mover, Node destination, Pathfinder finder) { }
    public MovementPulse(Entity mover, Node destination) { W.emit("movementTo", destination instanceof core.game.world.map.Location ? ((core.game.world.map.Location) destination).json() : (Object) destination.getId()); }
    @Override public boolean update() { W.emit("walkStep"); return false; }
}
