package content.data.skill;

import core.game.world.update.flag.context.Animation;

/** Adapter: getHatchet answers the case's declared hatchet animation, or null. */
public final class SkillingTool {
    private final Animation animation;
    private SkillingTool(int animation) { this.animation = new Animation(animation); }
    public Animation getAnimation() { return animation; }
    public static SkillingTool getHatchet(core.game.node.entity.player.Player player) {
        Object v = oracle.W.state.get("hatchet");
        return v == null ? null : new SkillingTool(((Number) v).intValue());
    }
}
