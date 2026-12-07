package core.game.node.entity.impl;
import core.game.world.update.flag.context.Animation;
import oracle.W;
/** Adapter: the priority constants and a recorded animation. */
public final class Animator {
    public enum Priority { LOW, MID, HIGH, VERY_HIGH }
    public boolean animate(Animation animation) {
        W.emit("animate", animation.getId(), animation.getPriority() == null ? null : animation.getPriority().name());
        return true;
    }
}
