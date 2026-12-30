package core.cache.def.impl;
/** Adapter: forId(id).getHandlers().put(key, handler) is recorded. */
public final class ItemDefinition {
    private final int id;
    private ItemDefinition(int id) { this.id = id; }
    public static ItemDefinition forId(int id) { return new ItemDefinition(id); }
    public Handlers getHandlers() { return new Handlers(id); }
    public static final class Handlers {
        private final int id;
        Handlers(int id) { this.id = id; }
        public Object put(String key, Object handler) { oracle.W.emit("putItemHandler", id, key, handler.getClass().getName()); return null; }
    }
}
