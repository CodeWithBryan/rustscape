package core.game.node.entity.skill;
import oracle.W;
import org.json.simple.JSONObject;
/** Adapter: the constants (pinned text spliced in) and the recorded level reads, experience and lifepoints of an entity. */
public final class Skills {
    /* SKILL_CONSTANTS */
    private final Object owner;
    public Skills() { this(null); }
    public Skills(Object owner) { this.owner = owner; }
    private int declared(String key, int skill) {
        Object v = ((JSONObject) W.stateOf(owner).get(key)).get(Integer.toString(skill));
        return v == null ? 1 : ((Number) v).intValue();
    }
    public int getLevel(int skill) { W.emitAs(owner, "level", skill); return declared("levels", skill); }
    /** getLevel(skill, discardAssist): the same declared level. */
    public int getLevel(int skill, boolean discardAssist) { W.emit("levelAssist", skill, discardAssist); return declared("levels", skill); }
    public int getStaticLevel(int skill) { W.emitAs(owner, "staticLevel", skill); return declared("static", skill); }
    public int getLifepoints() { W.emitAs(owner, "lifepoints"); return W.numberOf(owner, "lifepoints"); }
    public int getMaximumLifepoints() { W.emitAs(owner, "maxLifepoints"); return W.numberOf(owner, "maxLifepoints"); }
    public double getPrayerPoints() { W.emitAs(owner, "prayerPoints"); return ((Number) W.stateOf(owner).get("prayer")).doubleValue(); }
    public void decrementPrayerPoints(double amount) { W.emitAs(owner, "decrementPrayer", W.bits(amount)); }
    public int heal(int amount) { W.emitAs(owner, "heal", amount); return 0; }
    public void addExperience(int skill, double experience) { W.emitAs(owner, "xp", skill, W.bits(experience)); }
    public void addExperience(int skill, double experience, boolean playerMod) { W.emit("xpMod", skill, W.bits(experience), playerMod); }
}
