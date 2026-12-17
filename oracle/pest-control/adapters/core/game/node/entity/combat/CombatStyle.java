package core.game.node.entity.combat;

/** Adapter: the styles (getSwingHandler for PCShifterNPC's handler). */
public enum CombatStyle {
    MELEE, RANGE, MAGIC;
    public CombatSwingHandler getSwingHandler() { return new RangeSwingHandler(); }
}
