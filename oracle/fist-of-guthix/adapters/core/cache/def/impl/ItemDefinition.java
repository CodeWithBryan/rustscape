package core.cache.def.impl;

/** Adapter: an item definition's name and examine, as the case declares them ("names", "examines"). */
public class ItemDefinition {
    private final int id;
    private ItemDefinition(int id) { this.id = id; }
    public static ItemDefinition forId(int id) { return new ItemDefinition(id); }
    public String getName() { return oracle.W.text("names", id); }
    public String getExamine() { return oracle.W.text("examines", id); }
}
