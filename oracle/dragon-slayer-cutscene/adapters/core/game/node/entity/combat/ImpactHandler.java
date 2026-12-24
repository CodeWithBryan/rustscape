package core.game.node.entity.combat;
import core.game.node.entity.Entity;
/** Adapter: manualHit is recorded. */
public final class ImpactHandler {
    public enum HitsplatType { NORMAL }
    private final Entity owner;
    public ImpactHandler(Entity owner) { this.owner = owner; }
    public Object manualHit(Entity source, int hit, HitsplatType type) {
        oracle.W.emit("manualHit", oracle.W.label(owner), oracle.W.label(source), hit, type.name());
        return null;
    }
}
