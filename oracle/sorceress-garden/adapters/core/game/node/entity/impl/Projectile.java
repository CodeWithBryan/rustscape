package core.game.node.entity.impl;
import core.game.node.entity.Entity;
import oracle.W;
/** Adapter: create(start, end, graphic) and send(), recorded. */
public final class Projectile {
    private final Entity start, end;
    private final int graphic;
    private Projectile(Entity start, Entity end, int graphic) { this.start = start; this.end = end; this.graphic = graphic; }
    public static Projectile create(Entity start, Entity end, int graphic) { return new Projectile(start, end, graphic); }
    public void send() { W.emit("projectile", start.who(), end.who(), graphic); }
}
