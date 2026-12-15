package core.game.container.impl;
import core.game.container.Container;
import core.game.node.item.Item;
import oracle.W;
/** Adapter: the equipment's slots from the case's declared "worn" (slot -> id). */
public final class EquipmentContainer extends Container {
    public static final int SLOT_RING = 12;
    public EquipmentContainer() { super("equipment"); }
    public Item get(int slot) {
        W.emit("get", "equipment", slot);
        int id = W.entry("worn", String.valueOf(slot));
        return id == 0 ? null : new Item(id);
    }
}
