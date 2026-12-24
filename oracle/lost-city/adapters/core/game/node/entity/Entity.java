package core.game.node.entity;

import oracle.W;

/** Adapter: an entity's activity and removeAttribute (recorded). Not a port. */
public class Entity extends core.game.node.Node {
    public boolean active = true;
    public boolean isActive() { W.emit("isActive", W.name(this)); return active; }
    public void removeAttribute(String key) { W.emit("removeAttribute", W.name(this), key); }
}
