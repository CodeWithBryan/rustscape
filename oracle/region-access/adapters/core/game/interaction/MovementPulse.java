package core.game.interaction;
import core.game.node.Node;
import core.game.node.entity.Entity;
import core.game.system.task.Pulse;
import core.game.world.map.Location;
import kotlin.jvm.functions.Function2;
import oracle.W;
/** Adapter: the constructor records the target and its destination override's answer; pulse() is the subclass's. */
public abstract class MovementPulse extends Pulse {
    public MovementPulse(Entity mover, Node destination) {
        super(1, mover, destination);
        W.emit("movementPulse", destination == null ? null : destination.getId(), null, null);
    }
    public MovementPulse(Entity mover, Node destination, DestinationFlag flag, Function2<Entity, Node, Location> method) {
        super(1, mover, destination);
        Location at = method == null ? null : method.invoke(mover, destination);
        W.emit("movementPulse", destination == null ? null : destination.getId(), flag == null ? null : "flag",
               at == null ? null : W.tile(at));
    }
}
