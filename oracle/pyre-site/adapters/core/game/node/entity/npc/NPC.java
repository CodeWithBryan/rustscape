package core.game.node.entity.npc;

import core.game.node.entity.Entity;
import core.game.world.map.Location;
import oracle.W;

/** Adapter: an NPC (its index in the case's list names it) with its combat pulse. Not a port. */
public class NPC extends Entity {
    private final int id;
    /** The case's answer to properties.combatPulse.isAttacking. */
    public boolean attacking;
    private final Properties properties = new Properties();
    public NPC(int id, Location location) {
        this.id = id;
        this.location = location;
        W.npcs.add(this);
    }
    @Override public int getId() { return id; }
    public Properties getProperties() { return properties; }
    public void init() { W.emit("npcInit", W.name(this), getClass().getSimpleName(), id, W.loc(location)); }
    public void clear() { W.emit("npcClear", W.name(this)); }
    public void moveStep() { W.emit("npcMoveStep", W.name(this)); }
    public void handleTickActions() { W.emit("super.handleTickActions", W.name(this)); }
    public boolean isAttackable(Entity entity, core.game.node.entity.combat.CombatStyle style, boolean message) {
        W.emit("super.isAttackable", W.name(this), W.name(entity), message);
        return true;
    }
    public void finalizeDeath(Entity killer) { W.emit("super.finalizeDeath", W.name(this), W.name(killer)); }

    public final class Properties {
        private final CombatPulse combatPulse = new CombatPulse();
        public CombatPulse getCombatPulse() { return combatPulse; }
    }
    public final class CombatPulse {
        public boolean isAttacking() { return attacking; }
        public void attack(Entity target) { W.emit("npcAttack", W.name(NPC.this), W.name(target)); }
    }
}
