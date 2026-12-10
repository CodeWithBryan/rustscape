package core.game.node.entity.combat;
import core.game.node.entity.Entity;
import oracle.W;
/** Adapter: the magic base bodies, recorded. */
public class MagicSwingHandler extends CombatSwingHandler {
    @Override public void impact(Entity entity, Entity victim, BattleState state) { W.emit("magic.impact", state.getEstimatedHit()); }
    @Override public InteractionType isAttackable(Entity entity, Entity victim) { W.emit("magic.isAttackable"); return InteractionType.STILL_INTERACT; }
}
