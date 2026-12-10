package core.game.node.entity.skill;
import oracle.W;
/** Adapter: the pinned skill constants, the declared levels and the NPC's declared lifepoints ("lp"). */
public final class Skills {
    /* SKILL_CONSTANTS */
    private final boolean npc;
    public Skills(boolean npc) { this.npc = npc; }
    public int getLevel(int skill) { W.emit("level", skill); return W.level(skill); }
    public void addExperience(int skill, double experience, boolean playerMod) { W.emit("addExperience", skill, W.bits(experience), playerMod); }
    public int getStaticLevel(int skill) { W.emit("staticLevel", skill); return W.level(skill); }
    public void updateLevel(int skill, int amount, int maximum) { W.emit("updateLevel", skill, amount, maximum); }
    public int getMaximumLifepoints() { W.emit("maxLifepoints"); return W.number("npcLifepoints"); }
    public int getLifepoints() { W.emit("lifepoints"); return W.number("lp"); }
    @SuppressWarnings("unchecked")
    public void setLifepoints(int value) { W.emit("setLifepoints", value); W.state.put("lp", (long) value); }
    public int heal(int amount) { W.emit("heal", amount); return 0; }
    public void decrementPrayerPoints(double amount) { W.emit("decrementPrayer", W.bits(amount)); }
}
