package content.minigame.mta.impl;
import core.game.node.entity.player.Player;
/** Adapter: the zone's statue move is recorded. */
public final class TelekineticZone {
    public static TelekineticZone getZone(Player player) { return new TelekineticZone(); }
    public void moveStatue() { oracle.W.emit("moveStatue"); }
}
