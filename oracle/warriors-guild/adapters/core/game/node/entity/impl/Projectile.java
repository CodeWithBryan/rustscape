package core.game.node.entity.impl;
import core.game.world.map.Location;
import oracle.W;
/** Adapter: create(...).send() recorded. */
public final class Projectile {
    private final Location from, to;
    private final int id;
    private final int[] rest;
    private Projectile(Location from, Location to, int id, int[] rest) { this.from = from; this.to = to; this.id = id; this.rest = rest; }
    public static Projectile create(Location start, Location destination, int projectileId, int startHeight, int endHeight, int startDelay, int speed, int angle, int distance) {
        return new Projectile(start, destination, projectileId, new int[] { startHeight, endHeight, startDelay, speed, angle, distance });
    }
    public void send() { W.emit("projectile", from.json(), to.json(), id, W.ints(rest)); }
}
