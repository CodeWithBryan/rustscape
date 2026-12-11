package core.game.node.entity;
import core.game.node.Node;
import java.util.LinkedHashMap;
/** Adapter: the attributes (a map kept per entity; the snapshot shows the player's). */
public abstract class Entity extends Node {
    public final LinkedHashMap<String, Object> attributes = new LinkedHashMap<>();
    @SuppressWarnings("unchecked")
    public <T> T getAttribute(String key) { return (T) attributes.get(key); }
    @SuppressWarnings("unchecked")
    public <T> T getAttribute(String key, T fallback) {
        Object v = attributes.get(key);
        return v == null ? fallback : (T) v;
    }
    public void setAttribute(String key, Object value) { attributes.put(key, value); }
    public void removeAttribute(String key) { attributes.remove(key); }
}
