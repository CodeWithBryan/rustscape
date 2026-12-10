package core.cache.def.impl;
/** Adapter: forId and the case's declared name. */
public final class ItemDefinition {
    private final int id;
    private ItemDefinition(int id) { this.id = id; }
    public static ItemDefinition forId(int id) { return new ItemDefinition(id); }
    public String getName() { return oracle.W.name(id); }
}
