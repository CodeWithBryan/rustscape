package core.cache.def.impl;
import oracle.W;
/** Adapter: the declared NPC names. */
public final class NPCDefinition {
    private final int id;
    private NPCDefinition(int id) { this.id = id; }
    public static NPCDefinition forId(int id) { return new NPCDefinition(id); }
    public oracle.Handlers getHandlers() { return new oracle.Handlers("npc", id); }
    public String getName() { W.emit("npcName", id); return W.npcName(id); }
}
