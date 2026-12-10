package core.game.node.entity.combat;
import core.game.node.entity.Entity;
/** Adapter: the members the slayer NPCs' handlers override. */
public abstract class CombatSwingHandler {
    public abstract void impact(Entity entity, Entity victim, BattleState state);
    public abstract InteractionType isAttackable(Entity entity, Entity victim);
    public int swing(Entity entity, Entity victim, BattleState state) { throw new UnsupportedOperationException("swing"); }
}
