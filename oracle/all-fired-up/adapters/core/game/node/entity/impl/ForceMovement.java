package core.game.node.entity.impl;

import core.game.node.entity.Entity;
import core.game.world.map.Direction;
import core.game.world.map.Location;
import core.game.world.update.flag.context.Animation;
import oracle.W;

/** Adapter: ForceMovement.run(e, start, destination, startAnim, animation, direction, pathSpeed) records its arguments; the end animation records when set. */
public class ForceMovement {
    private final String name;
    private ForceMovement(String name) { this.name = name; }
    public static ForceMovement run(Entity e, Location start, Location destination, Animation startAnim, Animation animation, Direction direction, int pathSpeed) {
        // The original's start() reads the destination: a null one fails there.
        if (destination == null) throw new NullPointerException("destination");
        W.emit("forceMovement", e.name, W.loc(start), W.loc(destination), startAnim.getId(), animation.getId(), direction.name(), pathSpeed);
        return new ForceMovement(e.name);
    }
    private Animation endAnimation;
    public Animation getEndAnimation() { return endAnimation; }
    public void setEndAnimation(Animation a) { W.emit("forceEndAnimation", name, a.getId()); endAnimation = a; }
}
