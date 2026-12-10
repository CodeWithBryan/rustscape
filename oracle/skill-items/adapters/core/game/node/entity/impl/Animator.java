package core.game.node.entity.impl;
/** Adapter: the priority constants, and animate recorded. */
public final class Animator {
    public enum Priority { LOW, MID, HIGH, VERY_HIGH }
    public boolean animate(core.game.world.update.flag.context.Animation animation) {
        oracle.W.emit("animatorAnimate", animation.getId());
        return true;
    }
}
