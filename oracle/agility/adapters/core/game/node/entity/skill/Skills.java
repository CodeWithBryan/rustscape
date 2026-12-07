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
    // getStaticLevel: recorded, the case's "static" else its "level".
    public int getStaticLevel(int skill) {
        oracle.W.emit("static_level", skill);
        Object v = oracle.W.state.get("static");
        return v == null ? oracle.W.number("level") : ((Number) v).intValue();
    }
    public int updateLevel(int skill, int amount, int maximum) {
        oracle.W.emit("update_level", skill, amount, maximum);
        return 0;
    }
    public int getLifepoints() {
        oracle.W.emit("lifepoints");
        return oracle.W.number("lifepoints");
    }
    // addExperience(slot, experience) is pinned: addExperience(slot, experience, false).
    public void addExperience(final int slot, double experience) {
		addExperience(slot, experience, false);
	}
    public void addExperience(int skill, double experience, boolean playerMod) {
        oracle.W.emit("experience", skill, oracle.W.bits(experience), playerMod);
    }
}
