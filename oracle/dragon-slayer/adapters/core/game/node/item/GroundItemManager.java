package core.game.node.item;
import core.game.node.entity.player.Player;
import core.game.world.map.Location;
import oracle.W;
/** Adapter: GroundItemManager.create and get, recorded (the ground item is not modelled; create's answer is not read). */
public final class GroundItemManager {
    public static Object create(Item item, Player player) {
        W.emit("groundCreate", player.index, item.getId(), item.getAmount());
        return null;
    }
    public static Object create(Item item, Location location, Player player) {
        W.emit("groundCreateAt", player == null ? null : player.index, item.getId(), item.getAmount(), W.loc(location));
        return null;
    }
    public static Object get(int id, Location location, Player player) { throw new IllegalStateException("GroundItemManager.get is not modelled"); }
}
