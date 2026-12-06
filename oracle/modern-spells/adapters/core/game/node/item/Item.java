package core.game.node.item;
import core.cache.def.impl.ItemDefinition;
import core.game.node.Node;
import oracle.W;
/** Adapter: id, amount, charge (1000 unless given, as the original's constructors) and slot; the name and definition are the case's declared ones (plain reads, not recorded). */
public class Item extends Node {
    private final int id, charge; private int amount; private int index = -1;
    public Item(int id) { this(id, 1); }
    public Item(int id, int amount) { this(id, amount, 1000); }
    public Item(int id, int amount, int charge) { this.id = id; this.amount = amount; this.charge = charge; }
    /** An inventory slot's item. */
    public static Item inSlot(int id, int amount, int slot) {
        Item known = W.slots.get(slot);
        if (known != null && known.id == id && known.amount == amount) return known;
        Item item = new Item(id, amount); item.index = slot;
        W.slots.put(slot, item);
        return item;
    }
    @Override public int getId() { return id; }
    public int getAmount() { return amount; }
    public void setAmount(int amount) { this.amount = amount; }
    public int getCharge() { return charge; }
    public int getSlot() { return index; }
    public int getIndex() { return index; }
    @Override public String getName() { return W.itemName(id); }
    public ItemDefinition getDefinition() { return ItemDefinition.forId(id); }
    @Override public Item asItem() { return this; }
    @SuppressWarnings("unchecked")
    public org.json.simple.JSONArray json() { org.json.simple.JSONArray a = new org.json.simple.JSONArray(); a.add(id); a.add(amount); return a; }
    @Override public String toString() { return "Item id=" + id + ", name=" + getName() + ", amount=" + amount; }
}
