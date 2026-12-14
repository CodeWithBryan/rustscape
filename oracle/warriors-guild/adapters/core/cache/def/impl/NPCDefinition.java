package core.cache.def.impl;
import java.util.HashMap;
import oracle.W;
/** Adapter: each handler put recorded with the id and kept. */
public final class NPCDefinition {
    private final int id;
    private NPCDefinition(int id) { this.id = id; }
    public static NPCDefinition forId(int id) { return new NPCDefinition(id); }
    public HashMap<String, Object> getHandlers() {
        return new HashMap<String, Object>() {
            @Override public Object put(String key, Object value) {
                W.emit("npc", id, key);
                oracle.Oracle.handlers.put("npc:" + id + ":" + key, value);
                return null;
            }
        };
    }
    public static void setOptionHandler(String option, Object handler) {
        W.emit("npcOption", option);
        oracle.Oracle.handlers.put("npc:" + option, handler);
    }
}
