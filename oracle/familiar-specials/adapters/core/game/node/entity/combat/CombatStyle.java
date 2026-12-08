package core.game.node.entity.combat;
// The three styles; getSwingHandler answers the recording handler of the style.
public enum CombatStyle {
    MELEE, RANGE, MAGIC;
    public CombatSwingHandler getSwingHandler() { return new CombatSwingHandler(this); }
}
