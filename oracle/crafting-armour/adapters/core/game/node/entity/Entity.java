package core.game.node.entity;
import core.game.node.Node;
import core.game.system.task.Pulse;
import java.util.HashMap;
import java.util.Map;
import oracle.W;
/** Adapter: the pulse manager and an attribute store the case resets. */
public abstract class Entity extends Node {
    private final PulseManager pulses = new PulseManager();
    public final Attributes attributes = new Attributes();
    public PulseManager getPulseManager() { return pulses; }
    public Map<String, Object> getAttributes() { return attributes; }
    /** Keys are stored as given, with any "/save:" prefix removed, as GameAttributes does. */
    @SuppressWarnings("unchecked")
    public <T> T getAttribute(String key, T fail) {
        Object value = attributes.get(key);
        W.emit("getAttribute", key, value == null);
        return value == null ? fail : (T) value;
    }
    public void setAttribute(String key, Object value) {
        W.emit("setAttribute", key, value);
        attributes.store(key.replace("/save:", ""), value);
    }
    /** Adapter: the map getAttributes() answers; a put on it is recorded. */
    public static final class Attributes extends HashMap<String, Object> {
        @Override public Object put(String key, Object value) {
            W.emit("putAttribute", key, value);
            return super.put(key, value);
        }
        public void store(String key, Object value) { super.put(key, value); }
    }
    /** Adapter: run records the pulse and keeps it for the driver. */
    public static final class PulseManager {
        public void run(Pulse pulse) { W.run(pulse); }
    }
}
