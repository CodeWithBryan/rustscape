package core.game.node.entity.npc;

import core.game.node.entity.Entity;
import core.game.world.map.Location;
import oracle.W;

/** Adapter: a declared NPC (labelled by the case); its world calls record. */
public class NPC extends Entity {
    private int walkRadius;

    public NPC(int id, Location location) {
        super(W.nextLabel, id, location);
    }

    public int getWalkRadius() {
        return walkRadius;
    }

    public void setWalkRadius(int r) {
        walkRadius = r;
    }

    public boolean isInvisible() {
        boolean v = W.flag(this, "invisible");
        W.emit("isInvisible", name, v);
        return v;
    }

    public void finalizeDeath(Entity killer) {
        W.emit("finalizeDeath", name, killer.name);
    }

    public void resetWalk() {
        W.emit("resetWalk", name);
    }

    public void handleTickActions() {
        W.emit("npcTick", name);
    }

    public Location getMovementDestination() {
        W.emit("superMovementDestination", name);
        return null;
    }
}
