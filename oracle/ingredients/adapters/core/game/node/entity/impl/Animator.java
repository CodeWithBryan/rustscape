package core.game.node.entity.impl;
import core.game.world.update.flag.context.Animation;
import oracle.W;
/** Adapter: the priority constants and a recorded animate. */
public final class Animator {
    public enum Priority { LOW, MID, HIGH, VERY_HIGH }
    public boolean animate(Animation animation) {
        W.emit("animate", animation.getId(), animation.getDelay(), animation.getPriority() == null ? null : animation.getPriority().name());
        return true;
    }
    public void forceAnimation(Animation animation) {
        W.emit("forceAnimation", animation.getId());
    }
}
