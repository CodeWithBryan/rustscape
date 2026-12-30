package core.game.node.item;
/** Adapter: create is recorded. */
public final class GroundItemManager {
    public static GroundItem create(GroundItem item) {
        oracle.W.emit("groundCreate", item.getId(), item.getAmount(), oracle.W.label(item.location), oracle.W.label(item.dropper));
        return item;
    }
}
