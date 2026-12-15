package core.game.node.entity;

import java.util.HashMap;
import java.util.Map;

/**
 * Adapter: an entity's attributes (GameAttributes' "/save:" prefix stripped on set and get) and location. Not a
 * port.
 */
public class Entity extends core.game.node.Node {
    public final Map<String, Object> attributes = new HashMap<>();
    public int x, y, z;
    private static String key(String key) { return key.startsWith("/save:") ? key.substring(6) : key; }
    public void setAttribute(String key, Object value) { attributes.put(key(key), value); }
    @SuppressWarnings("unchecked")
    public <T> T getAttribute(String key, T fail) {
        Object v = attributes.get(key(key));
        return v == null ? fail : (T) v;
    }
}
