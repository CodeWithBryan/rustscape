package core.game.node.item;
import core.game.node.entity.player.Player;
/** Adapter: create(item, player) is recorded. */
public final class GroundItemManager {
    public static Object create(Item item, Player player) {
        oracle.W.emit("groundCreate", item.getId(), item.getAmount(), oracle.W.label(player));
        return null;
    }
}
