package core.cache.def.impl;

/** Adapter: an NPC definition's handler map, each put recorded. */
public final class NPCDefinition {
    private final java.util.Map<String, Object> handlers;
    private NPCDefinition(int id) { handlers = new oracle.W.Handlers(id); }
    public static NPCDefinition forId(int id) { return new NPCDefinition(id); }
    public java.util.Map<String, Object> getHandlers() { return handlers; }
}
