package core.cache.def.impl;
/** Adapter: forId(id).getHandlers().put(key, handler) is recorded. */
public final class SceneryDefinition {
    private final int id;
    private SceneryDefinition(int id) { this.id = id; }
    public static SceneryDefinition forId(int id) { return new SceneryDefinition(id); }
    public Handlers getHandlers() { return new Handlers(id); }
    public static final class Handlers {
        private final int id;
        Handlers(int id) { this.id = id; }
        public Object put(String key, Object handler) { oracle.W.emit("putHandler", id, key, handler.getClass().getName()); return null; }
    }
}
