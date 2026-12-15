package core.game.node.entity.impl;
import core.game.node.entity.Entity;
import core.game.world.map.Direction;
import core.game.world.map.Location;
import core.game.world.update.flag.context.Animation;
import oracle.W;
/** Adapter: ForceMovement.run's overloads the content calls, recorded with their arguments; setEndAnimation recorded. */
public final class ForceMovement {
    /** ForceMovement.WALKING_SPEED. */
    public static final int WALKING_SPEED = 10;
    private static Object anim(Animation a) { return a == null ? null : a.getId(); }
    public static ForceMovement run(Entity e, Location start, Location destination, Animation startAnim, Animation animation, Direction direction, int pathSpeed) {
        W.emit("forceMove", W.tile(start), W.tile(destination), anim(startAnim), anim(animation), direction == null ? null : direction.name(), WALKING_SPEED, pathSpeed);
        return new ForceMovement();
    }
    public static ForceMovement run(Entity e, Location start, Location destination, Animation animation, int speed) {
        W.emit("forceMove", W.tile(start), W.tile(destination), null, anim(animation), null, WALKING_SPEED, speed);
        return new ForceMovement();
    }
    public void setEndAnimation(Animation endAnimation) { W.emit("endAnimation", anim(endAnimation)); }
}
