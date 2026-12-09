package core.game.node.entity.combat.equipment;
/** Adapter: the constant MagicSpell names (unread here). */
public final class WeaponInterface {
    public static final int STYLE_DEFENSIVE_CAST = 6;
    public void selectAutoSpell(int buttonId, boolean adjustAttackStyle, boolean forced) { oracle.W.emit("selectAutoSpell", buttonId, adjustAttackStyle, forced); }
}
