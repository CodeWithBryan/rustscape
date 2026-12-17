package core.game.node.entity.npc;

import core.cache.def.impl.NPCDefinition;
import core.game.node.entity.Entity;
import core.game.node.entity.combat.BattleState;
import core.game.node.entity.combat.CombatStyle;
import core.game.node.entity.skill.Skills;
import core.game.world.map.Location;
import oracle.W;

/**
 * Adapter: an NPC made by NPC.create (its class's construct when an AbstractNPC registered the id), named "n" and its
 * creation index. NPC.init marks it active. Its life points are the case's "lifepoints"/"maxLifepoints" by id (100),
 * its combat level "combat" by id (50); "set" operations change its state.
 */
public class NPC extends Entity {
    private int id;
    private final int originalId;
    public int walkRadius;
    private final NPCDefinition definition;

    public NPC(int id, Location location) {
        this.id = this.originalId = id;
        this.location = location;
        this.definition = new NPCDefinition(id, this);
        if (location != null) {
            handle = "n" + W.npcs.size();
            W.npcs.add(this);
            int lp = W.intOf("lifepoints", id, 100);
            skills = new Skills(this, lp, W.intOf("maxLifepoints", id, lp));
            properties.combatLevel = W.intOf("combat", id, 50);
            W.emit("npcCreate", id, location, handle);
        }
    }

    public static NPC create(int id, Location location, Object... objects) {
        AbstractNPC proto = AbstractNPC.forId(id);
        return proto != null ? proto.construct(id, location, objects) : new NPC(id, location);
    }

    @Override public int getId() { return id; }
    public NPCDefinition getDefinition() { return definition; }
    public void init() { W.emit("superInit", this); active = true; }
    public void tick() { W.emit("superTick", this); }
    public void onImpact(Entity entity, BattleState state) {
        W.emit("superImpact", this);
        // The case's hits as NPC.onImpact leaves them (a dead victim's are neutralised there).
        if (state != null && W.superHits != null) {
            state.setEstimatedHit(W.superHits[0]);
            state.setSecondaryHit(W.superHits[1]);
        }
    }
    public void finalizeDeath(Entity killer) { W.emit("superFinalize", this); }
    public void commenceDeath(Entity killer) { }
    public boolean isAttackable(Entity entity, CombatStyle style, boolean message) { return true; }
    public boolean shouldPreventStacking(Entity mover) { return false; }
    public core.game.node.entity.combat.CombatSwingHandler getSwingHandler(boolean swing) { return null; }
    public void setWalks(boolean b) { W.emit("walks", this, b); }
    public void setRespawn(boolean b) { W.emit("respawn", this, b); }
    public void setAggressive(boolean b) { W.emit("aggressive", this, b); }
    public void transform(int id) { W.emit("transform", this, id); this.id = id; }
    public void reTransform() { W.emit("reTransform", this); this.id = originalId; }
    public void sendChat(String text) { W.emit("chat", this, text); }
    public void clear() { W.emit("clear", this); active = false; }
    public void teleport(Location l) { W.emit("teleport", this, l); location = l; }
}
