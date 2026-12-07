package core.game.node.entity.skill;
import oracle.W;
/** Adapter: the pinned skill constants, the declared level and recorded experience. */
public final class Skills {
    /* SKILL_CONSTANTS */
    public int getLevel(int skill) { W.emit("level", skill); return W.number("level"); }
    public void addExperience(int skill, double experience, boolean playerMod) { W.emit("addExperience", skill, W.bits(experience), playerMod); }
    public void addExperience(int skill, double experience) { addExperience(skill, experience, false); }
}
