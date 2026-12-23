package core.game.node.item;
import core.game.node.entity.player.Player;
import oracle.W;
/** Adapter: GroundItemManager.create(item, player), recorded (the ground item is not modelled; its answer is not read). */
public final class GroundItemManager {
    public static Object create(Item item, Player player) {
        W.emit("groundCreate", player.index, item.getId(), item.getAmount());
        return null;
    }
}
