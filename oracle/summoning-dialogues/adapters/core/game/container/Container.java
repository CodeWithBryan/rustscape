package core.game.container;
import core.game.node.item.Item;
import oracle.W;
/** The inventory: add is recorded and answered by the case's "room". */
public final class Container {
    public boolean room;
    public boolean add(Item item) { W.emit("inventoryAdd", item.id, item.amount); return room; }
}
