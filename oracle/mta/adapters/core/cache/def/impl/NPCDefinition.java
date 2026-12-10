package core.cache.def.impl;
public final class NPCDefinition {
    private final int id; private NPCDefinition(int id) { this.id = id; }
    public static NPCDefinition forId(int id) { return new NPCDefinition(id); }
    public Handlers getHandlers() { return new Handlers("npc", id); }
}
