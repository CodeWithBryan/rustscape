package core.game.node.entity.combat.equipment;
/** Adapter: the constants DummyRoom reads (values of the pinned WeaponInterface) and AttackStyle. */
public final class WeaponInterface {
    public static final int BONUS_STAB = 0, BONUS_SLASH = 1, BONUS_CRUSH = 2;
    public static final int STYLE_ACCURATE = 0, STYLE_AGGRESSIVE = 1, STYLE_CONTROLLED = 2, STYLE_DEFENSIVE = 3;
    public static final class AttackStyle {
        private final int style, bonusType;
        public AttackStyle(int style, int bonusType) { this.style = style; this.bonusType = bonusType; }
        public int getStyle() { return style; }
        public int getBonusType() { return bonusType; }
    }
}
