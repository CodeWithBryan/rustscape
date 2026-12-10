package core.game.node.entity.combat;
import core.game.node.entity.Entity;
import oracle.W;
/** Adapter: the hitsplat constants (pinned text) and a recorded manualHit. */
public final class ImpactHandler {
    public enum HitsplatType { /* HITSPLAT_TYPES */ }
    public Object manualHit(Entity source, int hit, HitsplatType type) {
        W.emit("manualHit", source == W.player, hit, type == null ? null : type.name());
        return null;
    }
}
