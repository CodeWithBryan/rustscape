package content.data.skill;
import core.game.world.update.flag.context.Animation;
/** Adapter: a field type of SkillPulse; getTool's answer carries the case's animation. */
public final class SkillingTool {
    private final Animation animation;
    public SkillingTool() { this(-1); }
    public SkillingTool(int animation) { this.animation = new Animation(animation); }
    public Animation getAnimation() { return animation; }
}
