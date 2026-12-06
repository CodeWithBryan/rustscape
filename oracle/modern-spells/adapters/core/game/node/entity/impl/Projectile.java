package core.game.node.entity.impl;
import core.game.node.entity.Entity;
import core.game.world.map.Location;
import oracle.W;
/** Adapter: the factories the sources call; send records the projectile. getSpeed is the pinned formula. */
public final class Projectile {
    private final Object[] fields;
    private Projectile(Object... fields) { this.fields = fields; }
    public static Projectile create(Entity start, Entity victim, int id, int startHeight, int endHeight, int delay, int speed, int angle, int distance) { return new Projectile(); }
    public static Projectile create(Location start, Location destination, int id, int startHeight, int endHeight, int delay, int speed, int angle, int distance) {
        return new Projectile(start.json(), destination.json(), id, startHeight, endHeight, delay, speed, angle, distance);
    }
    public static int getSpeed(Entity source, Location targetLoc) {
        return (int) (46 + (source.getLocation().getDistance(targetLoc) * 5));
    }
    public void send() { W.emit("projectile", fields); }
}
