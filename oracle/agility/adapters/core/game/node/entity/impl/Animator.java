package core.game.node.entity.impl;
import core.game.world.update.flag.context.Animation;
// The original Priority constants; forceAnimation is recorded.
public class Animator {
    /* PRIORITY */
    private final Object entity;
    public Animator(Object entity) { this.entity = entity; }
    public void reset() { oracle.W.emit("animator_reset", oracle.W.label(entity)); }
    public boolean forceAnimation(Animation animation) {
        oracle.W.emit("force_animate", oracle.W.label(entity), animation.getId(), animation.getPriority().name());
        return true;
    }
}
