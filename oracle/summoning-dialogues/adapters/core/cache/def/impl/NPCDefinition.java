package core.cache.def.impl;
import java.util.HashMap;
import java.util.Map;
import oracle.W;
/** forId(id).getHandlers().put(key, handler) is recorded. */
public final class NPCDefinition {
    private final int id;
    private NPCDefinition(int id) { this.id = id; }
    public static NPCDefinition forId(int id) { return new NPCDefinition(id); }
    public Map<String, Object> getHandlers() {
        return new HashMap<String, Object>() {
            @Override public Object put(String key, Object value) {
                W.emit("npcHandler", id, key, value.getClass().getName());
                return null;
            }
        };
    }
}
