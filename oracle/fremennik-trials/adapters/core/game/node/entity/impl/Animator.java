package core.game.node.entity.impl;

import core.game.world.update.flag.context.Animation;
import core.game.world.update.flag.context.Graphics;
import oracle.W;

/** Adapter: Animator.animate (recorded) and its priorities. Not a port. */
public class Animator {
    public enum Priority { LOW, MID, HIGH, VERY_HIGH }
    private final core.game.node.entity.Entity owner;
    public Animator(core.game.node.entity.Entity owner) { this.owner = owner; }
    public boolean animate(Animation animation) {
        W.emit("animate", W.name(owner), animation.getId(), animation.priorityName());
        return true;
    }
    public boolean animate(Animation animation, Graphics graphics) {
        W.emit("animateGraphics", W.name(owner), animation.getId(), animation.priorityName(), graphics.getId());
        return true;
    }
}
