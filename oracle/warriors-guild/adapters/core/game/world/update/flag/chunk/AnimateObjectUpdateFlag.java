package core.game.world.update.flag.chunk;
import core.game.world.update.flag.context.Animation;
import oracle.W;
/** Adapter: the flag recorded with its object and animation. */
public final class AnimateObjectUpdateFlag {
    private final Animation animation;
    public AnimateObjectUpdateFlag(Animation animation) { this.animation = animation; }
    public void record() { W.emit("animateObject", animation.getObject().json(), animation.getId()); }
}
