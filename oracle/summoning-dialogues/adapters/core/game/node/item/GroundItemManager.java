package core.game.node.item;
import core.game.node.entity.player.Player;
import core.game.world.map.Location;
import oracle.W;
public final class GroundItemManager {
    public static Object create(Item item, Location location, Player player) { W.emit("groundItem", item.id, location.list(), "@" + player.key); return null; }
}
