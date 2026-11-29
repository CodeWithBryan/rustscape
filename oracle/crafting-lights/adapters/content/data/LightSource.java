package content.data;
import core.game.node.entity.player.Player;
import core.game.node.item.Item;
import oracle.W;
/**
 * Adapter: getActiveLightSource answers the case's declared active product (or null for none) and getProduct an
 * Item of it. The original's table and its inventory and equipment search are not here.
 */
public final class LightSource {
    private final Item product;
    private LightSource(int id) { this.product = new Item(id); }
    public Item getProduct() { return product; }
    public static LightSource getActiveLightSource(Player player) {
        Object id = W.state.get("active");
        W.emit("activeLightSource");
        return id == null ? null : new LightSource(((Number) id).intValue());
    }
}
