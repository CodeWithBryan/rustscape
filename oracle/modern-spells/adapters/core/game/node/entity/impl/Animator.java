package core.game.node.entity.impl;
import oracle.W;
/** Adapter: the priorities, and forceAnimation (SpellTablets' break) recorded. */
public final class Animator {
    public enum Priority { LOW, MID, HIGH, VERY_HIGH }
    private final Object owner;
    public Animator(Object owner) { this.owner = owner; }
    public boolean forceAnimation(core.game.world.update.flag.context.Animation animation) {
        W.emitAs(owner, "forceAnimation", animation.getId(), animation.getPriority().name());
        return true;
    }
}
