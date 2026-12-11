package core.game.node.entity.skill;
import oracle.W;
/** Adapter: the pinned skill constants, the declared levels and the experience recorded. */
public final class Skills {
    /* SKILL_CONSTANTS */
    public int getLevel(int skill) { W.emit("level", skill); return W.entry("levels", skill); }
    public int getStaticLevel(int skill) { W.emit("staticLevel", skill); return W.entry("staticLevels", skill); }
    public void addExperience(int skill, double experience, boolean playerMod) { W.emit("addExperience", skill, experience, playerMod); }
}
