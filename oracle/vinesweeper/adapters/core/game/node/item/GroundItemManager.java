package core.game.node.item;

import core.game.node.entity.player.Player;
import oracle.W;

/** Adapter: GroundItemManager.create recorded. */
public final class GroundItemManager {
    public static Object create(Item item, Player player) {
        W.emit("groundCreate", player.name, item.getId(), item.getAmount());
        return null;
    }
}
