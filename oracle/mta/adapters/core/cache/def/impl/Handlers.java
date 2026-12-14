package core.cache.def.impl;
import oracle.W;
/** Adapter: a definition's handler map; each put is recorded and the handler kept. */
public final class Handlers {
    public static Object handler;
    private final String kind; private final int id;
    Handlers(String kind, int id) { this.kind = kind; this.id = id; }
    public Object put(String key, Object value) { W.emit("register", kind, id, key); handler = value; return null; }
}
