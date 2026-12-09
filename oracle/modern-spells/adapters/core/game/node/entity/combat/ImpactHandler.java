package core.game.node.entity.combat;
import oracle.W;
/** Adapter: the hitsplat types the sources name and the manual hit, recorded on its entity. */
public final class ImpactHandler {
    public enum HitsplatType { NORMAL, POISON, MISS, DISEASE }
    private final Object owner;
    public ImpactHandler(Object owner) { this.owner = owner; }
    public void manualHit(core.game.node.entity.Entity source, int hit, HitsplatType type) {
        W.emitAs(owner, "manualHit", hit, type == null ? null : type.name());
    }
}
