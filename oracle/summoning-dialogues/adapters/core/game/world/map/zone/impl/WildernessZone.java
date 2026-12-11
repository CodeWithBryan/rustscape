package core.game.world.map.zone.impl;
import core.game.node.entity.player.Player;
import oracle.W;
public final class WildernessZone {
    public static boolean checkTeleport(Player player, int level) {
        W.emit("checkTeleport", level);
        return player.teleportAllowed;
    }
}
