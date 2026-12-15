package core.game.node.item;

import core.game.node.entity.player.Player;
import core.game.world.map.Location;
import oracle.W;

/** Adapter: the case's declared ground items ("ground": [id, x, y, z] each, any owner); create and destroy record. */
public final class GroundItemManager {
    public static GroundItem get(int id, Location l, Player player) {
        return W.ground(id, l) ? new GroundItem(id, l) : null;
    }
    public static GroundItem create(Item item, Location l, Player player) {
        W.emit("groundCreate", item.getId(), W.loc(l), player.name);
        return new GroundItem(item.getId(), l);
    }
    public static boolean destroy(GroundItem g) { W.emit("groundDestroy", g.getId(), W.loc(g.getLocation())); return true; }
}
