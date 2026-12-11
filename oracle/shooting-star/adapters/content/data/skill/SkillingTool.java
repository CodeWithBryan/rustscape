package content.data.skill;

import core.game.node.entity.player.Player;
import core.game.world.update.flag.context.Animation;
import org.rs09.consts.Items;
import oracle.W;

/** Adapter: the constants spliced from the pinned enum; getPickaxe answers the case's declared `pickaxe` (a constant's name, or none). */
public enum SkillingTool {
    /* CONSTANTS */;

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
    public double getRatio() { return ratio; }
    public Animation getAnimation() { return animation; }
    public static SkillingTool getPickaxe(Player player) {
        Object name = W.state.get("pickaxe");
        W.emit("getPickaxe", name);
        return name == null ? null : valueOf((String) name);
    }
}
