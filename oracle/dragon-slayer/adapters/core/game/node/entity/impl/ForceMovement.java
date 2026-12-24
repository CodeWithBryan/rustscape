package core.game.node.entity.impl;
import core.game.node.entity.Entity;
import core.game.world.map.Location;
import core.game.world.update.flag.context.Animation;
import oracle.W;
/** Adapter: ForceMovement(e, start, destination, animation).run(e, speed), recorded (the movement is not modelled). */
public class ForceMovement {
    private final Entity e;
    private final Location start, destination;
    private final Animation animation;
    public ForceMovement(Entity e, Location start, Location destination, Animation animation) {
        this.e = e; this.start = start; this.destination = destination; this.animation = animation;
    }
    public void run(final Entity e, final int speed) {
        W.emit("forceMovement", this.e.who(), W.loc(start), W.loc(destination), animation.getId(), e.who(), speed);
    }
}
