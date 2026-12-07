package oracle;

import java.util.HashMap;

/** A definition's handler map: each put is recorded and kept in W.handlers. */
public final class Handlers extends HashMap<String, Object> {
    private final String kind;
    private final int id;
    public Handlers(String kind, int id) { this.kind = kind; this.id = id; }
    @Override public Object put(String key, Object value) {
        W.emit("putHandler", kind, id, key, value.getClass().getSimpleName());
        W.handlers.put(kind + ":" + id + ":" + key, value);
        return null;
    }
}
