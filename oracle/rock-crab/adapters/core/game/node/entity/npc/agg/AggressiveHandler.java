package core.game.node.entity.npc.agg;

import core.game.node.entity.Entity;

/** Adapter: keeps its behaviour. */
public final class AggressiveHandler {
    private final AggressiveBehavior behavior;
    public AggressiveHandler(Entity entity, AggressiveBehavior behavior) { this.behavior = behavior; }
    public AggressiveBehavior getBehavior() { return behavior; }
}
