package core.game.node.entity.npc;

import core.game.world.map.Location;
import oracle.W;

/** Adapter: an NPC (its index in the case's list names it). `new NPC(id)` is recorded. Not a port. */
public class NPC extends core.game.node.entity.Entity {
    private final int id;
    public NPC(int id) {
        this.id = id;
        W.npcs.add(this);
        W.emit("npcNew", id, W.name(this));
    }
    /** A world NPC of the case ("npcs"), unrecorded. */
    public NPC(int id, Location location, boolean world) {
        this.id = id;
        this.location = location;
        W.npcs.add(this);
    }
    @Override public int getId() { return id; }
}
