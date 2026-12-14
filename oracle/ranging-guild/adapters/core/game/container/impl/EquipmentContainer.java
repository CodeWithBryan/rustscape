package core.game.container.impl;
import core.game.container.Container;
import core.game.node.item.Item;
import oracle.W;
/** Adapter: the equipment, and its weapon from the case's declared "weapon" (an id, or null). */
public final class EquipmentContainer extends Container {
    public static final int SLOT_WEAPON = 3;
    public EquipmentContainer() { super("equipment"); }
    public Item get(int slot) {
        W.emit("get", "equipment", slot);
        Object weapon = slot == SLOT_WEAPON ? W.state.get("weapon") : null;
        return weapon == null ? null : new Item(((Number) weapon).intValue());
    }
}
