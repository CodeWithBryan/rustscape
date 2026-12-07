package core.game.node.entity.combat;
import core.game.node.entity.Entity;
/** Adapter: the members BansheeNPC's handler overrides. */
public abstract class CombatSwingHandler {
    public abstract void impact(Entity entity, Entity victim, BattleState state);
    public abstract InteractionType isAttackable(Entity entity, Entity victim);
}
