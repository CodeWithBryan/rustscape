package core.game.node.entity.combat;

import core.game.node.entity.Entity;
import oracle.W;

/** combatPulse.getVictim(): the victim the case declares. */
public class CombatPulse {
    private final Entity owner;
    public CombatPulse(Entity owner) { this.owner = owner; }
    public Entity getVictim() { W.emit("victim", owner.key); return owner.victim; }
}
