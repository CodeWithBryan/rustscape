package core.game.node.entity.impl;
import core.game.node.entity.combat.spell.CombatSpell;
import core.game.world.map.Location;
import oracle.W;
/** Adapter: the properties the sources read and write. */
public final class Properties {
    private final Object owner;
    public Properties(Object owner) { this.owner = owner; }
    /** getCombatPulse(): only isInCombat is read (TeleotherSpells' target). */
    public CombatPulse getCombatPulse() { return new CombatPulse(owner); }
    public static final class CombatPulse {
        private final Object owner;
        CombatPulse(Object owner) { this.owner = owner; }
        public boolean isInCombat() { W.emitAs(owner, "combatPulseInCombat"); return W.flagOf(owner, "inCombat"); }
    }
    public Location getTeleportLocation() { return null; }
    public void setTeleportLocation(Location location) { W.emit("teleportLocation", location.json()); }
    /** The case's autocast spell id ("autocast"), or null. */
    public CombatSpell getAutocastSpell() {
        W.emit("autocast");
        Object id = W.state.get("autocast");
        return id == null ? null : CombatSpell.withId(((Number) id).intValue());
    }
    public AttackStyle getAttackStyle() { throw new IllegalStateException("attack style is not covered"); }
    public static final class AttackStyle { public int getStyle() { return 0; } }
}
