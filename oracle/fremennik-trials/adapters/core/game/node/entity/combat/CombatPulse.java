package core.game.node.entity.combat;

import oracle.W;

/** Adapter: an entity's combat pulse: attack and stop recorded, isAttacking from the case ("attacking": names). Not a port. */
public class CombatPulse {
    private final core.game.node.entity.Entity owner;
    public CombatPulse(core.game.node.entity.Entity owner) { this.owner = owner; }
    public void attack(core.game.node.Node victim) { W.emit("combatAttack", W.name(owner), W.name(victim)); }
    public void stop() { W.emit("combatStop", W.name(owner)); }
    @SuppressWarnings("unchecked")
    public boolean isAttacking() {
        org.json.simple.JSONArray a = W.worldList("attacking");
        return a.contains(W.name(owner));
    }
}
