package core.game.node.entity.impl;
import core.game.node.entity.Entity;
import oracle.W;
// Projectile.magic/ranged record their arguments when sent; setSpeed overrides the distance-based speed.
public class Projectile {
    private final String kind; private final Entity source, victim; private final int id, start, end, delay, angle;
    private Integer speed;
    private Projectile(String kind, Entity source, Entity victim, int id, int start, int end, int delay, int angle) {
        this.kind = kind; this.source = source; this.victim = victim; this.id = id; this.start = start; this.end = end; this.delay = delay; this.angle = angle;
    }
    public static Projectile magic(Entity source, Entity victim, int id, int start, int end, int delay, int angle) {
        return new Projectile("magic", source, victim, id, start, end, delay, angle);
    }
    public static Projectile ranged(Entity source, Entity victim, int id, int start, int end, int delay, int angle) {
        return new Projectile("ranged", source, victim, id, start, end, delay, angle);
    }
    // create(source, victim, id, startHeight, endHeight, startDelay, speed): the original's angle 5.
    public static Projectile create(Entity source, Entity victim, int id, int start, int end, int delay, int speed) {
        Projectile p = new Projectile("create", source, victim, id, start, end, delay, 5);
        p.speed = speed;
        return p;
    }
    // create(source, victim, id): heights 40 and 36, delay 41, angle 5, the distance-based speed (recorded as null).
    public static Projectile create(Entity source, Entity victim, int id) { return new Projectile("create", source, victim, id, 40, 36, 41, 5); }
    public void setSpeed(int speed) { this.speed = speed; }
    public void send() { W.emit("projectile", kind, W.key(source), W.key(victim), id, start, end, delay, angle, speed); }
}
