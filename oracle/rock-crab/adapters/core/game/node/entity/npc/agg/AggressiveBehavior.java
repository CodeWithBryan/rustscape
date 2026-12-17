package core.game.node.entity.npc.agg;

import core.game.node.entity.Entity;
import oracle.W;

/** Adapter: the base canSelectTarget answers the case's "select" flag of the target. */
public class AggressiveBehavior {
    public boolean canSelectTarget(Entity entity, Entity target) {
        boolean v = W.flag(target.name, "select");
        W.emit("superSelect", entity.name, target.name, v);
        return v;
    }
    public boolean ignoreCombatLevelDifference() { return false; }
}
