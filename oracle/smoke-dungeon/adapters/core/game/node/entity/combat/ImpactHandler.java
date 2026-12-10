package core.game.node.entity.combat;

import core.game.node.entity.Entity;
import core.game.node.entity.player.Player;
import oracle.W;

/** Adapter: manualHit is recorded. */
public class ImpactHandler {
    private final Player owner;
    public ImpactHandler(Player owner) { this.owner = owner; }
    public static enum HitsplatType { MISS, NORMAL, POISON, DISEASE, NORMAL_1, VENOM }
    public void manualHit(Entity source, int hit, HitsplatType type) {
        W.emit("manualHit", owner.name, ((Player) source).name, hit, type.name());
    }
}
