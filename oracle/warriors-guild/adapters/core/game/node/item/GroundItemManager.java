package core.game.node.item;
import core.game.node.entity.player.Player;
import core.game.world.map.Location;
import oracle.W;
/** Adapter: each creation recorded. */
public final class GroundItemManager {
    public static GroundItem create(Item item, Location location, Player player) {
        W.emit("ground", item.getId(), item.getAmount(), location.json(), (long) player.idx, null);
        return null;
    }
    public static GroundItem create(GroundItem item) {
        W.emit("ground", item.getId(), item.getAmount(), item.getLocation().json(), (long) item.owner.idx, item.decay);
        return item;
    }
}
