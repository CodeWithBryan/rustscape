package core.game.node.item;
import core.cache.def.impl.ItemDefinition;
import core.game.node.Node;
import oracle.W;
/** Adapter: id, amount and slot; the name and definition are the case's declared ones (plain reads, not recorded). */
public class Item extends Node {
    private final int id, amount; private int index = -1;
    public Item(int id) { this(id, 1); }
    public Item(int id, int amount) { this.id = id; this.amount = amount; }
    public Item(int id, int amount, int index) { this(id, amount); this.index = index; }
    @Override public int getId() { return id; }
    public int getAmount() { return amount; }
    public int getSlot() { return index; }
    public int getIndex() { return index; }
    @Override public String getName() { return W.itemName(id); }
    public ItemDefinition getDefinition() { return ItemDefinition.forId(id); }
    @Override public Item asItem() { return this; }
    @SuppressWarnings("unchecked")
    public org.json.simple.JSONArray json() { org.json.simple.JSONArray a = new org.json.simple.JSONArray(); a.add(id); a.add(amount); return a; }
}
