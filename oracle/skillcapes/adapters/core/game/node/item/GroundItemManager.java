package core.game.node.item;
import core.game.node.entity.player.Player;
import oracle.W;
/** Adapter: records the drop. */
public final class GroundItemManager {
    public static Item create(Item item, Player player) { W.emit("ground", item.getId(), item.getAmount()); return item; }
}
