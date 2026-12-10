package core.game.world.map.zone.impl;
import core.game.node.entity.player.Player;
import oracle.W;
/** Adapter: records the check. */
public final class DarkZone {
    public static void checkDarkArea(Player player) { W.emit("checkDarkArea"); }
}
