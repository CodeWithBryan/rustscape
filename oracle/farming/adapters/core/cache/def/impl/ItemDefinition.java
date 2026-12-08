package core.cache.def.impl;

/** Adapter: an item definition's option handler map (each put recorded). */
public class ItemDefinition {
    private static final java.util.Map<Integer, ItemDefinition> DEFINITIONS = new java.util.HashMap<>();
    private final oracle.W.Handlers handlers;
    private ItemDefinition(int id) { handlers = new oracle.W.Handlers(id); }
    public static ItemDefinition forId(int id) { return DEFINITIONS.computeIfAbsent(id, ItemDefinition::new); }
    public java.util.Map<String, Object> getHandlers() { return handlers; }
}
