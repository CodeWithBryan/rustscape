package content.data.skill;
import core.game.world.update.flag.context.Animation;
// SkillingTool.getHatchet(player): recorded, answered from the case's "hatchet" (the tool's animation id; absent: no
// hatchet). Only the tool's animation is read.
public final class SkillingTool {
    private final Animation animation;
    private SkillingTool(int animation) { this.animation = new Animation(animation); }
    public Animation getAnimation() { return animation; }
    public static SkillingTool getHatchet(core.game.node.entity.player.Player player) {
        oracle.W.emit("hatchet");
        Object v = oracle.W.state.get("hatchet");
        return v == null ? null : new SkillingTool(((Number) v).intValue());
    }
}
