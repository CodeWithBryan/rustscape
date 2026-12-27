package core.game.node.entity.npc;

import core.game.world.map.Location;
import oracle.W;

/** Adapter: an NPC (its index in the case's list names it). Not a port. */
public class NPC extends core.game.node.entity.Entity {
    public NPC(int id, Location location) { this.id = id; this.location = location; W.npcs.add(this); }
    @Override public int getId() { W.emit("npcId", W.name(this)); return id; }
}
