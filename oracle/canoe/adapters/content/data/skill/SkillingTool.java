package content.data.skill;

import core.game.world.update.flag.context.Animation;
import org.rs09.consts.Items;

/**
 * Adapter: the original constants (pinned text); getHatchet(player) is recorded and answered by the case's
 * "hatchet" (a constant's name, or none).
 */
public enum SkillingTool {
    /* TOOL_CONSTANTS */

    private final int id;
    private final int level;
    private final double ratio;
    private final Animation animation;

    private SkillingTool(int id, int level, double ratio, Animation animation) {
        this.id = id;
        this.level = level;
        this.ratio = ratio;
        this.animation = animation;
    }

    public static SkillingTool getHatchet(core.game.node.entity.player.Player player) {
        oracle.W.emit("hatchet", "p");
        Object v = oracle.W.state.get("hatchet");
        return v == null ? null : valueOf((String) v);
    }

    public Animation getAnimation() {
        return animation;
    }
}
