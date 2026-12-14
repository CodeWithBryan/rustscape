package core.game.node.entity.combat;
import core.game.node.entity.Entity;
import oracle.W;
public final class ImpactHandler {
    public enum HitsplatType { NORMAL }
    private final String name;
    public ImpactHandler(String name) { this.name = name; }
    public void manualHit(Entity source, int hit, HitsplatType type) { W.emit("manualHit", name, hit); }
}
