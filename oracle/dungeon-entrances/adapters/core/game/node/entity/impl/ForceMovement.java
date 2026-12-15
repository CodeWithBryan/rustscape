package core.game.node.entity.impl;
import core.game.node.entity.Entity;
import core.game.world.map.Location;
import core.game.world.update.flag.context.Animation;
import oracle.W;
/** Adapter: the forced movement's arguments, recorded; the movement itself is force-movement-oracle's. */
public final class ForceMovement {
    public static ForceMovement run(Entity e, Location start, Location destination, Animation animation, int speed) {
        W.emit("forceMovement", W.tile(start), W.tile(destination), animation.getId(), speed);
        return new ForceMovement();
    }
    public void setEndAnimation(Animation animation) {
        W.emit("setEndAnimation", animation == null ? null : animation.getId());
    }
}
