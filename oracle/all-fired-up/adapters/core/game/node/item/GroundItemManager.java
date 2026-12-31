package core.game.node.item;

import core.game.node.entity.player.Player;
import oracle.W;

/** Adapter: GroundItemManager.create(item, player) (KingRoaldArravDialogue's reward when the inventory is full), recorded. Not a port. */
public final class GroundItemManager {
    private GroundItemManager() {}
    public static GroundItem create(Item item, Player player) {
        W.emit("groundCreate", player.name, item.getId(), item.getAmount());
        return null;
    }
}
