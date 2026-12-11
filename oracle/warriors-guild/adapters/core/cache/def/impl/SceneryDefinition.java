package core.cache.def.impl;
import java.util.HashMap;
import oracle.W;
/** Adapter: each handler put recorded with the id and kept. */
public final class SceneryDefinition {
    private final int id;
    private SceneryDefinition(int id) { this.id = id; }
    public static SceneryDefinition forId(int id) { return new SceneryDefinition(id); }
    public HashMap<String, Object> getHandlers() {
        return new HashMap<String, Object>() {
            @Override public Object put(String key, Object value) {
                W.emit("scenery", id, key);
                oracle.Oracle.handlers.put("scenery:" + id + ":" + key, value);
                return null;
            }
        };
    }
}
