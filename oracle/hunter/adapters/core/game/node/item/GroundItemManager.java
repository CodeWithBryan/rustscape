package core.game.node.item;
import oracle.W;
/** Adapter: creation and destruction are recorded. */
public final class GroundItemManager {
    public static GroundItem create(GroundItem item) { W.emit("createGround", item.serial); return item; }
    public static GroundItem create(Item item, core.game.node.entity.player.Player player) { W.emit("createGroundItem", item.getId(), item.getAmount()); return null; }
    public static GroundItem create(Item item, core.game.world.map.Location location, core.game.node.entity.player.Player player) { W.emit("createGroundAt", item.getId(), item.getAmount(), W.loc(location), W.label(player)); return null; }
    public static GroundItem destroy(GroundItem item) { W.emit("destroyGround", item == null ? null : item.serial); return item; }
}
