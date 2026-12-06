package core.game.node.entity.skill;
import oracle.W;
/** Adapter: the constants (pinned text spliced in) and the recorded level reads and experience. */
public final class Skills {
    /* SKILL_CONSTANTS */
    public int getLevel(int skill) {
        W.emit("level", skill);
        Object v = W.object("levels").get(Integer.toString(skill));
        return v == null ? 1 : ((Number) v).intValue();
    }
    public void addExperience(int skill, double experience) { W.emit("xp", skill, W.bits(experience)); }
}
