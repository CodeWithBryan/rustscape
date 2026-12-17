package core.game.container.impl;
import core.game.node.item.Item;
import oracle.W;
/** Adapter: the equipment over the case's declared "equipment" (slot to id); every call recorded. */
public final class EquipmentContainer extends core.game.container.Container {
    public static final int SLOT_WEAPON = 3;
    public Item get(int slot) {
        W.emit("equipmentGet", slot);
        Integer id = W.equipped(slot);
        return id == null ? null : new Item(id);
    }
    public Item replace(Item item, int slot) {
        W.emit("equipmentReplace", item == null ? null : item.getId(), slot);
        W.equip(slot, item == null ? null : item.getId());
        return null;
    }
    @Override public boolean remove(Item item) {
        W.emit("equipmentRemove", item.getId(), item.getAmount());
        for (int slot = 0; slot < 14; slot++) {
            Integer id = W.equipped(slot);
            if (id != null && id == item.getId()) { W.equip(slot, null); return true; }
        }
        return false;
    }
}
