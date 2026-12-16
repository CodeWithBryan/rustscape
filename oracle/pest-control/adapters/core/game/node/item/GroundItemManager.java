package core.game.node.item;

import core.game.node.entity.player.Player;
import oracle.W;

/** Adapter: create(item, player) is recorded. */
public final class GroundItemManager {
    public static Object create(Item item, Player player) { W.emit("groundItem", player, item.getId(), item.getAmount()); return null; }
}
