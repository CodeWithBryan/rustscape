package core.game.node.entity.combat;
import core.game.node.entity.combat.equipment.Ammunition;
import core.game.node.entity.combat.equipment.Weapon;
import core.game.node.entity.combat.spell.CombatSpell;
/** Adapter: the weapon, ammunition and spell a case declares. */
public final class BattleState {
    public Weapon weapon; public Ammunition ammunition; public CombatSpell spell;
    public Weapon getWeapon() { return weapon; }
    public Ammunition getAmmunition() { return ammunition; }
    public CombatSpell getSpell() { return spell; }
}
