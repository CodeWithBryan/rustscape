package core.game.node.entity.combat;

import core.game.node.entity.Entity;

/** Adapter: the impact member the arena's swing handler overrides. */
public abstract class CombatSwingHandler {
    public abstract void impact(Entity entity, Entity victim, BattleState state);
}
