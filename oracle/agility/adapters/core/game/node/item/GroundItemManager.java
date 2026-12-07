package core.game.node.item;
// create(item) is recorded.
public final class GroundItemManager {
    public static GroundItem create(GroundItem item) {
        oracle.W.emit("ground_item", item.item.getId(), item.item.getAmount(), oracle.W.loc(item.location));
        return item;
    }
}
