package core.game.node.item;

import oracle.W;

/** Adapter: GroundItemManager.create(item, player), recorded "ground". Not a port. */
public final class GroundItemManager {
    public static Object create(Item item, core.game.node.entity.player.Player player) { W.emit("ground", item.getId(), item.getAmount()); return null; }
}
