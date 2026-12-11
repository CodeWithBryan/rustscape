package core.game.node.item;
import oracle.W;
public final class GroundItemManager {
    public static GroundItem create(GroundItem item) { W.emit("groundCreate", item.tag); item.removed = false; return item; }
    public static GroundItem destroy(GroundItem item) { W.emit("groundDestroy", item.tag); item.removed = true; return item; }
}
