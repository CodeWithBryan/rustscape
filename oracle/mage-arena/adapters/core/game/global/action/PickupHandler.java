package core.game.global.action;

import core.game.node.entity.player.Player;
import core.game.node.item.GroundItem;
import oracle.W;

/** Adapter: the take records itself. */
public final class PickupHandler {
    public static boolean take(Player player, GroundItem item) { W.emit("take", player.name, item.getId(), W.loc(item.getLocation())); return true; }
}
