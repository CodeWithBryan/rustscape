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
    /** getLevel(skill, discardAssist): the same declared level. */
    public int getLevel(int skill, boolean discardAssist) {
        W.emit("levelAssist", skill, discardAssist);
        Object v = W.object("levels").get(Integer.toString(skill));
        return v == null ? 1 : ((Number) v).intValue();
    }
    public void addExperience(int skill, double experience) { W.emit("xp", skill, W.bits(experience)); }
    public void addExperience(int skill, double experience, boolean playerMod) { W.emit("xpMod", skill, W.bits(experience), playerMod); }
}
