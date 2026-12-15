package core.cache.def.impl;
import java.util.HashMap;
import java.util.Map;
import oracle.W;
/** Adapter: records what a plugin puts on an NPC definition's handlers (["npcOption", id, key]). */
public final class NPCDefinition {
    private final int id;
    private NPCDefinition(int id) { this.id = id; }
    public static NPCDefinition forId(int id) { return new NPCDefinition(id); }
    public Map<String, Object> getHandlers() {
        return new HashMap<String, Object>() {
            @Override public Object put(String key, Object value) {
                W.registerNpcOption(id, key);
                return null;
            }
        };
    }
}
