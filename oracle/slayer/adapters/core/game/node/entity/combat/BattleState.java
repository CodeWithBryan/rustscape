package core.game.node.entity.combat;
import core.game.node.entity.Entity;
import core.game.node.entity.combat.equipment.Ammunition;
import core.game.node.entity.combat.equipment.Weapon;
import core.game.node.entity.combat.spell.CombatSpell;
/** Adapter: the weapon, ammunition, spell, attacker and hits a case declares; neutralizeHits is the pinned body. */
public final class BattleState {
    public Weapon weapon; public Ammunition ammunition; public CombatSpell spell;
    public Entity attacker;
    private int estimatedHit = -1; private int secondaryHit = -1;
    public Weapon getWeapon() { return weapon; }
    public Ammunition getAmmunition() { return ammunition; }
    public CombatSpell getSpell() { return spell; }
    public Entity getAttacker() { return attacker; }
    public int getEstimatedHit() { return estimatedHit; }
    public void setEstimatedHit(int v) { estimatedHit = v; }
    public int getSecondaryHit() { return secondaryHit; }
    public void setSecondaryHit(int v) { secondaryHit = v; }
    /* NEUTRALIZE */
}
