package core.game.node.entity;
import core.game.node.Node;
import core.game.node.entity.combat.ImpactHandler;
import core.game.node.entity.impl.Animator;
import core.game.system.task.Pulse;
import core.game.world.map.Location;
import java.util.HashMap;
import java.util.Map;
import oracle.W;
/** Adapter: the pulse manager, the location, the animator, the impact handler and an attribute store. */
public abstract class Entity extends Node {
    private final PulseManager pulses = new PulseManager();
    private final Animator animator = new Animator();
    private final ImpactHandler impacts = new ImpactHandler();
    public final Map<String, Object> attributes = new HashMap<>();
    public PulseManager getPulseManager() { return pulses; }
    public Animator getAnimator() { return animator; }
    public ImpactHandler getImpactHandler() { return impacts; }
    public Location getLocation() { return Location.ofPlayer(); }
    /** The stored value or the default; "/save:" is removed from keys as GameAttributes does. */
    @SuppressWarnings("unchecked")
    public <T> T getAttribute(String key, T fail) {
        Object value = attributes.get(key);
        W.emit("getAttribute", key, value);
        return value == null ? fail : (T) value;
    }
    public void setAttribute(String key, Object value) {
        W.emit("setAttribute", key, value);
        attributes.put(key.replace("/save:", ""), value);
    }
    /** Adapter: run records the pulse and keeps it for the driver. */
    public static final class PulseManager {
        public void run(Pulse pulse) { W.run(pulse); }
    }
}
