package core.cache.def.impl;

/** Adapter: NPCDefinition.forId(id).getHandlers(). Not a port. */
public class NPCDefinition {
    private final Handlers handlers;
    NPCDefinition(int id) { handlers = new Handlers("npc", id); }
    public static NPCDefinition forId(int id) { return new NPCDefinition(id); }
    public java.util.Map<String, Object> getHandlers() { return handlers; }
}
