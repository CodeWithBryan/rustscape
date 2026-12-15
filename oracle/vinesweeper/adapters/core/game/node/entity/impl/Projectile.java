package core.game.node.entity.impl;

import core.game.node.entity.Entity;
import oracle.W;

/** Adapter: Projectile.create(...).send() recorded. */
public final class Projectile {
    private final Entity from, to;
    private final int gfx;

    private Projectile(Entity from, Entity to, int gfx) {
        this.from = from;
        this.to = to;
        this.gfx = gfx;
    }

    public static Projectile create(Entity from, Entity to, int gfx) {
        return new Projectile(from, to, gfx);
    }

    public void send() {
        W.emit("projectile", from.name, to.name, gfx);
    }
}
