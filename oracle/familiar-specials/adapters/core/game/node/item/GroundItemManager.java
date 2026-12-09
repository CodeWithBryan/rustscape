package core.game.node.item;
import core.game.node.entity.player.Player;
import core.game.world.map.Location;
import oracle.W;
// GroundItemManager.create(item, location, player): recorded.
public final class GroundItemManager {
    public static GroundItem create(Item item, Location l, Player player) {
        W.emit("ground_item", item.getId(), item.getAmount(), l.getX(), l.getY(), l.getZ(), player.key);
        return null;
    }
    public static void destroy(GroundItem item) { throw new UnsupportedOperationException(); }
}
