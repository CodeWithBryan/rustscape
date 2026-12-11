package core.game.node.entity.impl;
import core.game.node.entity.Entity;
import core.game.world.map.Location;
import oracle.W;
/** Adapter: the projectile's changes and its send, recorded. */
public final class Projectile {
    private final int ammunition;
    public Projectile(int ammunition) { this.ammunition = ammunition; }
    public Projectile transform(Entity source, Location l) {
        W.emit("projectileTransform", ammunition, l.getX(), l.getY(), l.getZ());
        return this;
    }
    public void setEndLocation(Location l) { W.emit("projectileEnd", l.getX(), l.getY(), l.getZ()); }
    public void setEndHeight(int height) { W.emit("projectileEndHeight", height); }
    public void send() { W.emit("projectileSend"); }
}
