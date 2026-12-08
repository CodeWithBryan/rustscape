package core.game.node.entity.impl;
import java.util.HashMap;
import java.util.Map;
import oracle.W;
/** Adapter: a node's attribute map; every write and read is recorded with the node's label. */
public final class GameAttributes {
    private final Object owner;
    private final Map<String, Object> values = new HashMap<>();
    public GameAttributes(Object owner) { this.owner = owner; }
    public void setAttribute(String key, Object value) {
        W.emit("setAttribute", W.label(owner), key, W.json(value));
        values.put(key, value);
    }
    @SuppressWarnings("unchecked")
    public <T> T getAttribute(String key, T fallback) {
        W.emit("getAttribute", W.label(owner), key);
        Object value = values.get(key);
        return value == null ? fallback : (T) value;
    }
    @SuppressWarnings("unchecked")
    public <T> T getAttribute(String key) {
        W.emit("getAttribute", W.label(owner), key);
        return (T) values.get(key);
    }
    /** A write without a record (the driver's own). */
    public void put(String key, Object value) { values.put(key, value); }
    /** The value without a record (the driver's own reads). */
    public Object peek(String key) { return values.get(key); }
    public void removeAttribute(String key) { W.emit("removeAttribute", W.label(owner), key); values.remove(key); }
}
