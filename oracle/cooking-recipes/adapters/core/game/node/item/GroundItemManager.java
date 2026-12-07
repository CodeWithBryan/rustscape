package core.game.node.item;
import core.game.node.entity.player.Player;
import oracle.W;
/** Adapter: a drop for the player, recorded. */
public final class GroundItemManager {
    public static Item create(Item item, Player player) { W.emit("groundCreate", item.getId(), item.getAmount()); return item; }
}
