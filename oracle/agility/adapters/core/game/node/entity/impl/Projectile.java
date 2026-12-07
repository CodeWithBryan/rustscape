package core.game.node.entity.impl;
import core.game.world.map.Location;
// create(start, destination, ...) and send() are recorded.
public class Projectile {
    private final Object[] row;
    private Projectile(Object[] row) { this.row = row; }
    public static Projectile create(Location start, Location destination, int projectileId, int startHeight, int endHeight, int startDelay, int speed, int angle, int distance) {
        return new Projectile(new Object[] { oracle.W.loc(start), oracle.W.loc(destination), projectileId, startHeight, endHeight, startDelay, speed, angle, distance });
    }
    public void send() { oracle.W.emit("projectile", row); }
}
