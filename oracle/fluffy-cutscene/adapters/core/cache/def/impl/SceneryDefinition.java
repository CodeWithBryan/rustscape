package core.cache.def.impl;
/** Adapter: forId(id).getHandlers().put(key, handler) is recorded. */
public final class SceneryDefinition {
    private final int id;
    private SceneryDefinition(int id) { this.id = id; }
    public static SceneryDefinition forId(int id) { return new SceneryDefinition(id); }
    public java.util.Map<String, Object> getHandlers() {
        return new java.util.AbstractMap<String, Object>() {
            @Override public java.util.Set<java.util.Map.Entry<String, Object>> entrySet() { return java.util.Collections.emptySet(); }
            @Override public Object put(String key, Object value) { oracle.W.emit("handler", id, key); return null; }
        };
    }
}
