package core.game.node.entity.skill;

/** Adapter: the skill constants as the pinned source declares them; static levels from the case (recorded). */
public final class Skills {
    /* SKILL_CONSTANTS */
    public int getStaticLevel(int skill) { int v = oracle.W.level(skill); oracle.W.emit("staticLevel", skill, v); return v; }
    public int getLevel(int skill) { throw oracle.W.unreached("Skills.getLevel"); }
    public boolean addExperience(int skill, double xp, boolean b) { throw oracle.W.unreached("Skills.addExperience"); }
}
