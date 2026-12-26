package core.game.node.entity.skill;

import oracle.W;

/** Adapter: the player's skills from the case ("levels" {skill: static level}, "mastered", lifepoints, prayer). Not a port. */
public class Skills {
    public static final int ATTACK = 0, DEFENCE = 1, STRENGTH = 2, HITPOINTS = 3, RANGE = 4, PRAYER = 5, MAGIC = 6,
        COOKING = 7, WOODCUTTING = 8, FLETCHING = 9, FISHING = 10, FIREMAKING = 11, CRAFTING = 12;
    private final core.game.node.entity.Entity owner;
    public Skills(core.game.node.entity.Entity owner) { this.owner = owner; }
    public int getLevel(int skill) {
        org.json.simple.JSONObject levels = (org.json.simple.JSONObject) W.get("levels");
        Object v = levels == null ? null : levels.get(Integer.toString(skill));
        return v == null ? 1 : ((Number) v).intValue();
    }
    public int getStaticLevel(int skill) { return getLevel(skill); }
    /** Skills.hasLevel(skill, level): getStaticLevel(skill) >= level. */
    public boolean hasLevel(int skill, int level) { return getStaticLevel(skill) >= level; }
    public int getMasteredSkills() {
        org.json.simple.JSONArray m = (org.json.simple.JSONArray) W.get("mastered");
        return m == null ? 0 : m.size();
    }
    public int getLifepoints() { return W.lifepoints; }
    public double getPrayerPoints() { return W.prayer; }
    public void decrementPrayerPoints(double amount) { W.emit("decrementPrayer", amount); W.prayer -= amount; }
}
