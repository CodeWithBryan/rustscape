package core.game.node.entity.skill;
import core.game.node.entity.Entity;
import oracle.W;
// The Skills ids (original text) and the two level members the classes call.
public final class Skills {
    /* SKILL_CONSTANTS */
    /* SKILL_NAME */
    private final Entity entity;
    public Skills(Entity entity) { this.entity = entity; }
    public int getStaticLevel(int slot) { W.emit("static_level", entity.key, slot); return W.level(entity.key, slot); }
    public int updateLevel(int slot, int amount, int maximum) { W.emit("update_level", entity.key, slot, amount, maximum); return 0; }
    public int updateLevel(int slot, int amount) { W.emit("update_level_by", entity.key, slot, amount); return 0; }
    public int getLevel(int slot) { W.emit("level", entity.key, slot); return W.dynamic(slot, W.number("dynamic", W.level(entity.key, slot))); }
    public int getLifepoints() { W.emit("lifepoints", entity.key); return W.number("hp", 10); }
    public int getMaximumLifepoints() { W.emit("maximum_lifepoints", entity.key); return W.number("maxHp", 10); }
    public void healNoRestrictions(int amount) { W.emit("heal_no_restrictions", entity.key, amount); }
    public void decrementPrayerPoints(double amount) { W.emit("decrement_prayer_points", entity.key, W.bits(amount)); }
    public int heal(int health) { W.emit("heal", entity.key, health); return 0; }
    public double addExperience(int slot, double experience) { W.emit("add_experience", entity.key, slot, W.bits(experience)); return 0; }
}
