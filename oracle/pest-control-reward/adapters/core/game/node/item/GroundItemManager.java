package core.game.node.item;

import core.game.node.entity.player.Player;

/** Adapter: create(item, player) records the drop. */
public final class GroundItemManager {
    public static Object create(Item item, Player player) {
        oracle.W.emit("ground", item.getId(), item.getAmount());
        return null;
    }
}
