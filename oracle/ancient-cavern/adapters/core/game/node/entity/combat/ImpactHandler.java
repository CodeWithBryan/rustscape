package core.game.node.entity.combat;

import core.game.node.entity.Entity;
import oracle.W;

/** Adapter: manualHit and setDisabledTicks are recorded. */
public final class ImpactHandler {
    public enum HitsplatType {
        NORMAL, NORMAL_1, MISS, POISON, DISEASE, DISEASE_1, VENOM
    }

    private final String owner;

    public ImpactHandler(String owner) {
        this.owner = owner;
    }

    public void manualHit(Entity source, int hit, HitsplatType type) {
        W.emit("manual_hit", owner, source.name, hit, type.name());
    }

    public void setDisabledTicks(int ticks) {
        W.emit("disable_impacts", owner, ticks);
    }
}
