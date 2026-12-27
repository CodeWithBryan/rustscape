package core.cache.def.impl;

/** Adapter: a definition's handlers map: put recorded "defHandler" with the kind, id and key. Not a port. */
public class Handlers extends java.util.HashMap<String, Object> {
    final String kind; final int id;
    Handlers(String kind, int id) { this.kind = kind; this.id = id; }
    @Override public Object put(String key, Object value) { oracle.W.emit("defHandler", kind, id, key); oracle.W.handlers.put(kind + ":" + id + ":" + key, value); return super.put(key, value); }
}
