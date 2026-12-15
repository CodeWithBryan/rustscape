package core.game.node.entity.impl;
import core.game.node.entity.Entity;
/** Adapter: magic keeps its arguments (the speed the original derives from the distance is not modelled); send records them. */
public final class Projectile {
    private final Entity start, end;
    private final int gfx, startHeight, endHeight, delay, angle;
    private Projectile(Entity start, Entity end, int gfx, int startHeight, int endHeight, int delay, int angle) {
        this.start = start; this.end = end; this.gfx = gfx; this.startHeight = startHeight; this.endHeight = endHeight; this.delay = delay; this.angle = angle;
    }
    public static Projectile magic(Entity start, Entity end, int gfx, int startHeight, int endHeight, int delay, int angle) {
        return new Projectile(start, end, gfx, startHeight, endHeight, delay, angle);
    }
    public void send() { oracle.W.emit("projectile", oracle.W.label(start), oracle.W.label(end), gfx, startHeight, endHeight, delay, angle); }
}
