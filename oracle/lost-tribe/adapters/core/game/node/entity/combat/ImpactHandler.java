package core.game.node.entity.combat;

/** Adapter: manualHit(source, amount, type), recorded "manualHit". Not a port. */
public class ImpactHandler {
    public enum HitsplatType { NORMAL }
    public Object manualHit(core.game.node.entity.Entity source, int amount, HitsplatType type) { oracle.W.emit("manualHit", amount, type.name()); return null; }
}
