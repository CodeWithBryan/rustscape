package core.game.node.entity.combat;
/** Adapter (compile-only): the battle state's setters the swing handlers call. */
public class BattleState {
    public void setSpell(Object spell) { throw new IllegalStateException("not modelled"); }
    public void setStyle(CombatStyle style) { throw new IllegalStateException("not modelled"); }
    public void setMaximumHit(int hit) { throw new IllegalStateException("not modelled"); }
    public void setEstimatedHit(int hit) { throw new IllegalStateException("not modelled"); }
}
