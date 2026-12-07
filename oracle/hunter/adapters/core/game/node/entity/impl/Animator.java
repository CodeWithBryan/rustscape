package core.game.node.entity.impl;
import core.game.world.update.flag.context.Animation;
import oracle.W;
/** Adapter shell around the pinned Priority enum; forceAnimation is recorded. */
public final class Animator {
    private final Object owner;
    public Animator(Object owner) { this.owner = owner; }
    public void forceAnimation(Animation animation) { W.emit("forceAnimation", W.label(owner), animation.getId()); }
    /* PRIORITY */
}
