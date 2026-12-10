package core.game.node.entity.combat;
import core.game.node.entity.Entity;
import oracle.W;
/** Adapter: the melee base bodies, recorded. */
public class MeleeSwingHandler extends CombatSwingHandler {
    @Override public void impact(Entity entity, Entity victim, BattleState state) { W.emit("melee.impact", state.getEstimatedHit()); }
    @Override public InteractionType isAttackable(Entity entity, Entity victim) { W.emit("melee.isAttackable"); return InteractionType.STILL_INTERACT; }
    @Override public int swing(Entity entity, Entity victim, BattleState state) { W.emit("melee.swing"); return 4; }
}
