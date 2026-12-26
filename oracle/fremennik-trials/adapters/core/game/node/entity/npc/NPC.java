package core.game.node.entity.npc;

import core.game.world.map.Location;
import oracle.W;

/** Adapter: an NPC (its index in the case's list names it); construction and every flag change are recorded. Not a port. */
public class NPC extends core.game.node.entity.Entity {
    private int id;
    public NPC(int id) {
        this.id = id;
        W.npcs.add(this);
        W.emit("npcNew", id, W.name(this), null);
    }
    public NPC(int id, Location location) {
        this.id = id;
        this.location = location;
        W.npcs.add(this);
        W.emit("npcNew", id, W.name(this), W.loc(location));
    }
    /** A world NPC of the case ("npcs"), unrecorded. */
    public NPC(int id, Location location, boolean world) {
        this.id = id;
        this.location = location;
        W.npcs.add(this);
    }
    @Override public int getId() { return id; }
    @Override public Location getLocation() { return location; }
    public void setWalks(boolean walks) { W.emit("setWalks", W.name(this), walks); }
    public void setRespawn(boolean respawn) { W.emit("setRespawn", W.name(this), respawn); }
    public void setNeverWalks(boolean neverWalks) { W.emit("setNeverWalks", W.name(this), neverWalks); }
    public boolean isNeverWalks() { throw new IllegalStateException("NPC.isNeverWalks is not modelled"); }
    public boolean isWalks() { throw new IllegalStateException("NPC.isWalks is not modelled"); }
    public boolean isRespawn() { throw new IllegalStateException("NPC.isRespawn is not modelled"); }
    public void handleTickActions() { W.emit("npcTick", W.name(this)); }
    public NPC transform(int to) { W.emit("transform", W.name(this), to); id = to; return this; }
    public boolean openShop(core.game.node.entity.player.Player player) { W.emit("openShop", W.name(this)); return true; }
    public boolean isAttackable(core.game.node.entity.Entity entity, core.game.node.entity.combat.CombatStyle style, boolean message) {
        W.emit("npcAttackable", W.name(this), W.name(entity));
        return true;
    }
}
