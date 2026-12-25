package core.game.node.entity.combat;
/** Adapter (compile-only beyond the names): the combat styles. */
public enum CombatStyle {
    MELEE, RANGE, MAGIC;
    public CombatSwingHandler getSwingHandler() { throw new IllegalStateException("not modelled"); }
}
