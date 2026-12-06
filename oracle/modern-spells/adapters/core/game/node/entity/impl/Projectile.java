package core.game.node.entity.impl;
import core.game.node.entity.Entity;
/** Adapter: the factory ModernListeners' unused companion constants call. */
public final class Projectile {
    public static Projectile create(Entity start, Entity victim, int id, int startHeight, int endHeight, int delay, int speed, int angle, int distance) { return new Projectile(); }
}
