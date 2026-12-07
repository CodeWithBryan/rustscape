package core.game.node.entity.skill;
import oracle.W;
/** Adapter: the pinned skill constants, the declared static and dynamic levels, a recorded setLevel and experience reward. */
public final class Skills {
    /* SKILL_CONSTANTS */
    public int getStaticLevel(int skill) { W.emit("staticLevel", skill); return W.number("static"); }
    public int getLevel(int skill) { W.emit("level", skill); return W.number("level"); }
    @SuppressWarnings("unchecked")
    /** Compile-only (FluffyDialogue). */
    public int updateLevel(int skill, int amount, int maximum) { throw new UnsupportedOperationException("not modelled"); }
    public void setLevel(int skill, int level) { W.emit("setLevel", skill, level); W.state.put("level", (long) level); }
    public void addExperience(int skill, double experience, boolean playerMod) { W.emit("xp", skill, W.bits(experience), playerMod); }
}
