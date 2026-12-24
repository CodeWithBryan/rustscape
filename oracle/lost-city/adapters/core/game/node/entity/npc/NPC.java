package core.game.node.entity.npc;

import core.game.node.Node;
import core.game.node.entity.Entity;
import core.game.world.map.Location;
import oracle.W;

/** Adapter: an NPC (its index in the case's list names it): walks, clear, the tick, combat and death super calls. Not a port. */
public class NPC extends Entity {
    private final int id;
    public NPC(int id, Location location) {
        this.id = id;
        this.location = location;
        W.npcs.add(this);
    }
    @Override public int getId() { return id; }
    @Override public Location getLocation() { W.emit("location", W.name(this)); return location; }
    public void setWalks(boolean walks) { W.emit("npcWalks", W.name(this), walks); }
    public boolean isWalks() { throw new IllegalStateException("NPC.isWalks is not modelled"); }
    public void init() { W.emit("npcInit", W.name(this)); }
    public void clear() { W.emit("npcClear", W.name(this)); }
    public void handleTickActions() { W.emit("super.handleTickActions", W.name(this)); }
    public boolean inCombat() {
        W.emit("inCombat", W.name(this));
        Object v = W.state.get("inCombat");
        return Boolean.TRUE.equals(v);
    }
    public void attack(Node target) { W.emit("attack", W.name(this), W.name(target)); }
    public void finalizeDeath(Entity killer) { W.emit("super.finalizeDeath", W.name(this), W.name(killer)); }
}
