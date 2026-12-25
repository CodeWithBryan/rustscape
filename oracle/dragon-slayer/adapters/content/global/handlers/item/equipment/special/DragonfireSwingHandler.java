package content.global.handlers.item.equipment.special;
import core.game.node.entity.Entity;
import core.game.node.entity.combat.BattleState;
/** Adapter (compile-only): the dragonfire handler Elvarg's swing handler makes and calls. */
public class DragonfireSwingHandler {
    public DragonfireSwingHandler(boolean meleeRange, int maximumHit, Object attack, boolean fire) { }
    public void adjustBattleState(Entity entity, Entity victim, BattleState state) { throw new IllegalStateException("not modelled"); }
    public void visualizeImpact(Entity entity, Entity victim, BattleState state) { throw new IllegalStateException("not modelled"); }
}
