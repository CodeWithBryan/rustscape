package core.game.node.entity.impl;
import core.game.node.entity.Entity;
import core.game.world.map.Direction;
import core.game.world.map.Location;
import core.game.world.update.flag.context.Animation;
import oracle.W;
/** Adapter: WALK_ANIMATION and the run the hunter sources make, recorded. */
public final class ForceMovement {
    public static final Animation WALK_ANIMATION = Animation.create(819);
    public static ForceMovement run(Entity e, Location start, Location destination, Animation startAnim, Animation animation, Direction direction, int speed) {
        W.emit("forceMove", W.label(e), W.loc(start), W.loc(destination), startAnim.getId(), animation.getId(), direction.name(), speed);
        return new ForceMovement();
    }
}
