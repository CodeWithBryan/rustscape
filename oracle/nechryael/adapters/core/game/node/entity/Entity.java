package core.game.node.entity;

import core.game.node.entity.combat.CombatPulse;
import core.game.world.map.Direction;
import core.game.world.map.Location;
import java.util.HashMap;
import java.util.Map;
import oracle.W;

/** The Entity members the behaviours reach; attributes follow GameAttributes' get and put. */
public class Entity implements core.game.node.Node {
    public final String key;
    public final Map<String, Object> attributes = new HashMap<>();
    // Named apart from the getters' Kotlin properties, so Kotlin calls the getters.
    public Location oracleLocation;
    public Direction oracleDirection;
    public boolean oracleActive = true;
    public boolean dead;
    public Entity victim;
    private final Properties properties = new Properties(this);

    public Entity(String key) { this.key = key; }

    @SuppressWarnings("unchecked")
    public <T> T getAttribute(String string, T fail) {
        W.emit("getAttribute", key, string);
        string = string.replace("/save:", "");
        Object object = attributes.get(string);
        if (object != null) {
            return (T) object;
        }
        return fail;
    }
    public void setAttribute(String k, Object value) {
        W.emit("setAttribute", key, k, W.render(value));
        attributes.put(k, value);
    }
    public Location getLocation() { W.emit("location", key); return oracleLocation; }
    public Direction getDirection() { W.emit("direction", key); return oracleDirection; }
    public boolean isActive() { W.emit("isActive", key); return oracleActive; }
    public Properties getProperties() { return properties; }
    public void attack(core.game.node.Node node) { W.emit("attack", key, ((Entity) node).key); }
    public void clear() { W.emit("clear", key); }

    public static final class Properties {
        private final CombatPulse pulse;
        Properties(Entity owner) { pulse = new CombatPulse(owner); }
        public CombatPulse getCombatPulse() { return pulse; }
    }
}
