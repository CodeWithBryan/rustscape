package core.cache.def.impl;
import oracle.W;
/** Adapter: an NPC's declared name and its handler map. */
public class NPCDefinition extends core.cache.def.Definition<Object> {
    private NPCDefinition(int id) { super("npc", id); }
    public static NPCDefinition forId(int id) { return new NPCDefinition(id); }
    public String getName() { W.emit("npcName", id); return W.name("npcNames", id); }
}
