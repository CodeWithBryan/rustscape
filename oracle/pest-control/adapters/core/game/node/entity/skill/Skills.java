package core.game.node.entity.skill;

import core.game.node.entity.Entity;
import oracle.W;

/** Adapter: an NPC's life points (declared by id: "lifepoints", "maxLifepoints", 100 when undeclared) and restore. */
public final class Skills {
    private final Entity entity;
    public int lifepoints, maximum;
    public Skills(Entity entity, int lifepoints, int maximum) { this.entity = entity; this.lifepoints = lifepoints; this.maximum = maximum; }
    public int getLifepoints() { return lifepoints; }
    public int getMaximumLifepoints() { return maximum; }
    public int heal(int amount) {
        W.emit("heal", entity, amount);
        lifepoints = Math.min(maximum, lifepoints + amount);
        return 0;
    }
    public void restore() { W.emit("restoreSkills", entity); }
}
