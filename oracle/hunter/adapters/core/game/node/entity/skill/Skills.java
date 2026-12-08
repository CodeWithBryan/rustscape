package core.game.node.entity.skill;
import oracle.W;
/** Adapter shell around the pinned skill constants; levels are the case's, experience is recorded. */
public final class Skills {
    /* SKILL_CONSTANTS */
    private final Object owner;
    public Skills(Object owner) { this.owner = owner; }
    public int getStaticLevel(int skill) { W.emit("staticLevel", W.label(owner), skill); return W.level(skill); }
    public int getLevel(int skill) { W.emit("level", W.label(owner), skill); return W.level(skill); }
    public void addExperience(int skill, double experience) { addExperience(skill, experience, false); }
    public void addExperience(int skill, double experience, boolean playerMod) { W.emit("xp", skill, W.bits(experience), playerMod); }
}
