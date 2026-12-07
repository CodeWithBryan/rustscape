package core.cache.def.impl;
import oracle.W;
/** Adapter: the handlers map records each put with the definition's id. */
public final class SceneryDefinition {
    private final int id;
    private SceneryDefinition(int id) { this.id = id; }
    public static SceneryDefinition forId(int id) { return new SceneryDefinition(id); }
    public java.util.Map<String, Object> getHandlers() {
        return new java.util.HashMap<String, Object>() {
            @Override public Object put(String key, Object value) {
                W.emit("sceneryHandler", id, key, value.getClass().getName());
                return null;
            }
        };
    }
}
