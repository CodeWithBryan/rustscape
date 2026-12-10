package core.game.container.impl;
import core.game.node.item.Item;
import oracle.W;
/** Adapter: the worn items of the case (`worn`: ids) and the weapon slot. */
public final class EquipmentContainer {
    public static final int SLOT_WEAPON = 3;
    public boolean containsAtLeastOneItem(Item... items) {
        org.json.simple.JSONArray ids = new org.json.simple.JSONArray();
        for (Item item : items) ids.add(item.getId());
        W.emit("containsAtLeastOneItem", ids);
        for (Item item : items) if (W.worn(item.getId())) return true;
        return false;
    }
    public boolean containsItem(Item item) { W.emit("containsItem", item.getId()); return W.worn(item.getId()); }
    public Item get(int slot) {
        W.emit("equipmentGet", slot);
        Object weapon = W.state.get("weapon");
        return slot == SLOT_WEAPON && weapon != null ? new Item(((Number) weapon).intValue()) : null;
    }
}
