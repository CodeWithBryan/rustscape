package core.game.node.entity;

import core.game.node.Node;
import core.game.world.map.Location;
import core.game.world.update.flag.context.Animation;
import core.game.world.update.flag.context.Graphics;
import oracle.W;
import org.json.simple.JSONObject;

/** Adapter: an entity labelled for the trace; its attributes, flags and location are the declared ones. */
public class Entity extends Node {
    public final String name;

    public Entity(String name, int id, Location location) {
        super(id, location);
        this.name = name;
    }

    @Override
    public Location getLocation() {
        return W.toLoc(W.entity(this).get("loc"));
    }

    private static String bare(String key) {
        return key.startsWith("/save:") ? key.substring(6) : key;
    }

    @SuppressWarnings("unchecked")
    public <T> T getAttribute(String key, T def) {
        JSONObject attrs = W.map(W.entity(this), "attrs");
        String k = bare(key);
        Object v = attrs.containsKey(k) ? attrs.get(k) : def;
        if (v instanceof Long) v = ((Long) v).intValue();
        W.emit("getAttribute", name, key, v instanceof Integer || v instanceof Boolean || v instanceof String ? v : String.valueOf(v));
        return (T) v;
    }

    @SuppressWarnings("unchecked")
    public <T> void setAttribute(String key, T value) {
        if (value instanceof Integer || value instanceof Boolean || value instanceof String) {
            W.map(W.entity(this), "attrs").put(bare(key), value);
            W.emit("setAttribute", name, key, value);
        } else {
            W.input = value;
            W.emit("setAttribute", name, key, "<lambda>");
        }
    }

    public void incrementAttribute(String key, int amount) {
        setAttribute(key, (Integer) getAttribute(key, 0) + amount);
    }

    public void lock() {
        W.emit("lock", name);
    }

    public void lock(int ticks) {
        W.emit("lock", name, ticks);
    }

    public void unlock() {
        W.emit("unlock", name);
    }

    public boolean animate(Animation a) {
        W.emit("animate", name, a.id);
        return true;
    }

    public boolean graphics(Graphics g) {
        W.emit("graphics", name, g.id);
        return true;
    }

    public boolean visualize(Animation a, Graphics g) {
        W.emit("visualize", name, a.id, g.id);
        return true;
    }

    public void faceLocation(Location l) {
        W.emit("faceLocation", name, W.loc(l));
    }

    public void sendChat(String text) {
        W.emit("chat", name, text);
    }

    public Locks getLocks() {
        return new Locks(this);
    }

    public Properties getProperties() {
        return new Properties(this);
    }

    public static final class Locks {
        private final Entity e;

        Locks(Entity e) {
            this.e = e;
        }

        public boolean isMovementLocked() {
            return W.flag(e, "movementLocked");
        }

        public boolean isInteractionLocked() {
            return W.flag(e, "interactionLocked");
        }
    }

    public static final class Properties {
        private final Entity e;

        Properties(Entity e) {
            this.e = e;
        }

        public Location getSpawnLocation() {
            return W.toLoc(W.entity(e).get("spawn"));
        }

        public Location getTeleportLocation() {
            return null;
        }

        public void setTeleportLocation(Location l) {
            W.emit("teleportLocation", e.name, W.loc(l));
        }
    }
}
