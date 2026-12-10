package core.cache.def.impl;
import oracle.W;
/** Adapter: getHandlers().put recorded with the NPC id and the key. */
public final class NPCDefinition {
    private final int id;
    private NPCDefinition(int id) { this.id = id; }
    public static NPCDefinition forId(int id) { return new NPCDefinition(id); }
    public java.util.Map<String, Object> getHandlers() {
        return new java.util.HashMap<String, Object>() {
            @Override public Object put(String key, Object value) {
                W.emit("npcHandler", id, key, value.getClass().getSimpleName());
                return null;
            }
        };
    }
}
