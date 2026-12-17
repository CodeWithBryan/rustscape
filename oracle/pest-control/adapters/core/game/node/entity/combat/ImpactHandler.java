package core.game.node.entity.combat;

import core.game.node.entity.Entity;
import oracle.W;

/** Adapter: manualHit, recorded with its source, hit, type and delay (-1 for the three-argument form). */
public final class ImpactHandler {
    private final Entity entity;
    public ImpactHandler(Entity entity) { this.entity = entity; }
    public static enum HitsplatType { MISS, NORMAL, POISON, DISEASE, NORMAL_1, VENOM; }
    public Object manualHit(Entity source, int hit, HitsplatType type) { W.emit("hit", entity, source, hit, type, -1); return null; }
    public Object manualHit(Entity source, int hit, HitsplatType type, int ticks) { W.emit("hit", entity, source, hit, type, ticks); return null; }
}
