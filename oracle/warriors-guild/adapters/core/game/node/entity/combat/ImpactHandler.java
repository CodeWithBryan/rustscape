package core.game.node.entity.combat;
import core.game.node.entity.Entity;
import core.game.node.entity.player.Player;
import oracle.W;
/** Adapter: manualHit recorded (the player hit, the amount, the delay of the four-argument overload). */
public final class ImpactHandler {
    public enum HitsplatType { NORMAL }
    private final Player player;
    public ImpactHandler(Player player) { this.player = player; }
    public Object manualHit(Entity source, int hit, HitsplatType type) { W.emit("manualHit", (long) player.idx, hit, null); return null; }
    public Object manualHit(Entity source, int hit, HitsplatType type, int ticks) { W.emit("manualHit", (long) player.idx, hit, ticks); return null; }
}
