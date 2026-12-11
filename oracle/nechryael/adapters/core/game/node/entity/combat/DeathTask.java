package core.game.node.entity.combat;

import core.game.node.entity.Entity;
import oracle.W;

public class DeathTask {
    public static boolean isDead(Entity e) { W.emit("isDead", e.key); return e.dead; }
}
