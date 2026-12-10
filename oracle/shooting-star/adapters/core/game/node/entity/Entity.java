package core.game.node.entity;
import core.game.node.Node;
import oracle.W;
/** Adapter: the attributes are the case's declared `attributes`, each read and write recorded. */
public abstract class Entity extends Node {
    @SuppressWarnings("unchecked")
    public <T> T getAttribute(String key, T fallback) {
        Object v = W.object("attributes").get(key.replace("/save:", ""));
        if (v instanceof Long) v = ((Long) v).intValue();
        T out = v == null ? fallback : (T) v;
        W.emit("getAttribute", key, fallback, out);
        return out;
    }
    @SuppressWarnings("unchecked")
    public void setAttribute(String key, Object value) {
        W.emit("setAttribute", key, value);
        W.object("attributes").put(key.startsWith("/save:") ? key.substring(6) : key, value);
    }
    @SuppressWarnings("unchecked")
    public void incrementAttribute(String key, int amount) {
        W.emit("incrementAttribute", key, amount);
        String k = key.startsWith("/save:") ? key.substring(6) : key;
        Object v = W.object("attributes").get(k);
        int current = v == null ? 0 : ((Number) v).intValue();
        W.object("attributes").put(k, current + amount);
    }
}
