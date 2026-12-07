package core.game.node.entity.combat;
import core.game.node.entity.Entity;
import oracle.W;
/** Adapter: records the manual hit. */
public final class ImpactHandler {
    public enum HitsplatType { NORMAL }
    public Object manualHit(Entity source, int hit, HitsplatType type) { W.emit("manualHit", hit, type.name()); return null; }
}
