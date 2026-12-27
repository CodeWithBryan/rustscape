package core.cache.def.impl;

/** Adapter: ItemDefinition.forId(id).getHandlers(). Not a port. */
public class ItemDefinition {
    private final Handlers handlers;
    ItemDefinition(int id) { handlers = new Handlers("item", id); }
    public static ItemDefinition forId(int id) { return new ItemDefinition(id); }
    public java.util.Map<String, Object> getHandlers() { return handlers; }
}
