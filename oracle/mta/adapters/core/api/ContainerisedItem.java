package core.api;
import core.game.container.Container;
import core.game.node.item.Item;
public final class ContainerisedItem {
    private final Container container; private final int itemId;
    public ContainerisedItem(Container container, int itemId) { this.container = container; this.itemId = itemId; }
    public boolean remove() { return container != null && container.remove(new Item(itemId)); }
    public boolean exists() { return container != null && itemId > -1; }
}
