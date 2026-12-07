package core.cache.def.impl;
import oracle.W;
/** Adapter: an item's declared name. */
public class ItemDefinition {
    private final int id;
    private ItemDefinition(int id) { this.id = id; }
    public static ItemDefinition forId(int id) { return new ItemDefinition(id); }
    public String getName() { W.emit("itemName", id); return W.name("itemNames", id); }
}
