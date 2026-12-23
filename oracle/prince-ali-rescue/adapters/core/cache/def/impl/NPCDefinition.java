package core.cache.def.impl;
import java.util.HashMap;
import java.util.Map;
import oracle.W;
/** Adapter: forId(id).getHandlers().put(key, handler), recorded and kept for the driver ("npc:id:key"). */
public final class NPCDefinition {
    private final int id;
    private NPCDefinition(int id) { this.id = id; }
    public static NPCDefinition forId(int id) { return new NPCDefinition(id); }
    public Map<String, Object> getHandlers() {
        return new HashMap<String, Object>() {
            @Override public Object put(String key, Object value) {
                W.emit("npcHandler", id, key, value.getClass().getSimpleName());
                W.options.put("npc:" + id + ":" + key, value);
                return null;
            }
        };
    }
}
