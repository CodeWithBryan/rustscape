package core.game.node.entity.combat;

import core.game.node.entity.Entity;
import oracle.W;

/** Adapter: isDead is the declared flag. */
public final class DeathTask {
    public static boolean isDead(Entity e) {
        boolean dead = W.flag(e, "dead");
        W.emit("isDead", e.name, dead);
        return dead;
    }
}
