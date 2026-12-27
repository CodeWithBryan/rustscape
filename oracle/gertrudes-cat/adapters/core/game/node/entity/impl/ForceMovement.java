package core.game.node.entity.impl;
import core.game.node.entity.Entity;
import core.game.world.map.Location;
import core.game.world.update.flag.context.Animation;
import oracle.W;
/** Adapter: ForceMovement.run(entity, start, destination, animation), recorded (the movement has its own corpus). */
public final class ForceMovement {
    public static ForceMovement run(Entity e, Location start, Location destination, Animation animation) {
        W.emit("forceMovement", e.who(), W.loc(start), W.loc(destination), animation.getId());
        return new ForceMovement();
    }
}
