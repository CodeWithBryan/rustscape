package core.game.node.entity.skill;
// The original constants and SKILL_NAME; getLevel, getLifepoints and addExperience are recorded and answered from the case.
public final class Skills {
    /* SKILL_CONSTANTS */
    /* SKILL_NAMES */
    public int getLevel(int skill) {
        oracle.W.emit("level", skill);
        return oracle.W.number("level");
    }
    public boolean hasLevel(int skill, int level) {
        oracle.W.emit("has_level", skill, level);
        return oracle.W.number("level") >= level;
    }
    public int getLifepoints() {
        oracle.W.emit("lifepoints");
        return oracle.W.number("lifepoints");
    }
    public void addExperience(int skill, double experience, boolean playerMod) {
        oracle.W.emit("experience", skill, oracle.W.bits(experience), playerMod);
    }
}
