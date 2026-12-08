package core.game.node.entity.impl;
import core.game.node.entity.Entity;
import oracle.W;
/**
 * Adapter: create(source, victim, id) with the original's defaults (heights 40 and 36, delay 41, angle 5, distance
 * the source's size << 5 (size 1 here), the speed from the distance; a null victim fails as the original's
 * victim.getLocation()); send records the projectile as sent.
 */
public final class Projectile {
    private final Entity source, victim;
    private final int id, startDelay, angle, distance;
    private int startHeight, endHeight, speed;
    private Projectile(Entity source, Entity victim, int id, int startHeight, int endHeight, int startDelay, int speed, int angle, int distance) {
        this.source = source; this.victim = victim; this.id = id; this.startHeight = startHeight; this.endHeight = endHeight;
        this.startDelay = startDelay; this.speed = speed; this.angle = angle; this.distance = distance;
    }
    public static Projectile create(Entity source, Entity victim, int projectileId) {
        int speed = (int) (46 + (source.getLocation().getDistance(victim.getLocation()) * 5));
        return new Projectile(source, victim, projectileId, 40, 36, 41, speed, 5, source == null ? 11 : 1 << 5);
    }
    public void setSpeed(int speed) { this.speed = speed; }
    public void setStartHeight(int startHeight) { this.startHeight = startHeight; }
    public void setEndHeight(int endHeight) { this.endHeight = endHeight; }
    public void send() { W.emit("projectile", W.label(source), W.label(victim), id, startHeight, endHeight, startDelay, speed, angle, distance); }
}
