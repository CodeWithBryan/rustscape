package core.game.node.entity;

import java.util.HashMap;
import java.util.Map;
import oracle.W;

/** Adapter: an entity's attributes, activity and face. Not a port. */
public class Entity extends core.game.node.Node {
    public final Map<String, Object> attributes = new HashMap<>();
    public boolean active = true;
    public boolean isActive() { return active; }
    public boolean face(Entity e) {
        W.emit("face", W.name(this), W.name(e));
        return true;
    }
    public void faceLocation(core.game.world.map.Location l) { W.emit("faceLocation", W.name(this), W.loc(l)); }
}
