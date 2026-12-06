package core.game.node.entity.combat;
import core.game.node.entity.Entity;
import oracle.W;
/** Adapter: MAGIC's handler records isAttackable. */
public enum CombatStyle {
    MELEE, RANGE, MAGIC;
    public CombatSwingHandler getSwingHandler() {
        final String name = name().toLowerCase();
        return new CombatSwingHandler() {
            @Override public void impact(Entity entity, Entity victim, BattleState state) { W.emit(name + ".impact"); }
            @Override public InteractionType isAttackable(Entity entity, Entity victim) { W.emit(name + ".isAttackable"); return InteractionType.MOVE_INTERACT; }
        };
    }
}
