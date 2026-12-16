package core.game.node.entity.combat;

import core.game.node.entity.Entity;

/** Adapter: isDead reads the case's "dead" state of the entity. */
public final class DeathTask {
    public static boolean isDead(Entity e) { return Boolean.TRUE.equals(e.attributes.get("@dead")); }
}
