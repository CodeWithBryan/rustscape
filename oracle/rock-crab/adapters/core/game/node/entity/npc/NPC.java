package core.game.node.entity.npc;

import core.game.node.entity.Entity;
import core.game.node.entity.npc.agg.AggressiveHandler;
import core.game.world.map.Location;
import oracle.W;

/** Adapter: an NPC named by its creation serial ("npc" + n); id, original id, transform and the field writes. */
public class NPC extends Entity {
    private int id;
    private final int originalId;
    private AggressiveHandler handler;
    public NPC(int id, Location location) {
        super("npc" + W.npcList.size(), location);
        this.id = id;
        this.originalId = id;
        W.npcList.add(this);
        if (location != null) W.emit("newNpc", name, id, W.loc(location));
    }
    public int getId() { return id; }
    public int getOriginalId() { return originalId; }
    public NPC transform(int id) { W.emit("transform", name, id); this.id = id; return this; }
    /** NPC.reTransform: nothing when the id is the original's, else transform(originalId) (recorded as one call). */
    public void reTransform() { W.emit("reTransform", name); if (originalId != id) id = originalId; }
    public void setWalks(boolean walks) { W.emit("walks", name, walks); }
    public void setAggressive(boolean aggressive) { W.emit("aggressive", name, aggressive); }
    public void setAggressiveHandler(AggressiveHandler h) { W.emit("aggressiveHandler", name); handler = h; }
    public AggressiveHandler getAggressiveHandler() { return handler; }
}
