package core.game.node.entity.combat;

import core.game.node.Node;
import core.game.node.entity.Entity;
import oracle.W;

/** Adapter: the combat pulse's style, attack, victim and attacking flag (state the case sets). */
public final class CombatPulse {
    private final Entity entity;
    public boolean attacking;
    public Entity victim;
    public CombatPulse(Entity entity) { this.entity = entity; }
    public void setStyle(CombatStyle style) { W.emit("style", entity, style); }
    public boolean isAttacking() { return attacking; }
    public void attack(Node victim) { W.emit("attack", entity, victim); }
    public Entity getVictim() { return victim; }
}
