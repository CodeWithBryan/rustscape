package core.game.node.entity;

import oracle.W;

/** Adapter: an entity; its attribute increment is the player's (recorded). Not a port. */
public class Entity extends core.game.node.Node {
    @Override public core.game.world.map.Location getLocation() { W.emit("location", W.name(this)); return location; }
    public void incrementAttribute(String key, int amount) {
        W.emit("incrementAttribute", W.name(this), key, amount);
        String k = W.strip(key);
        Object v = W.attributes.get(k);
        W.attributes.put(k, (v == null ? 0 : (Integer) v) + amount);
    }
}
