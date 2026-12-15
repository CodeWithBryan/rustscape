package core.game.node.entity.npc;

import core.game.node.entity.Entity;
import core.game.world.map.Location;
import oracle.W;

/** Adapter: an NPC named "npc#n" by creation order; its members record their calls. */
public class NPC extends Entity {
    private final int id;
    public NPC(int id) {
        super("npc#" + (W.npcs++), null);
        this.id = id;
        W.emit("npc", name, id);
    }
    @Override public int getId() { return id; }
    @Override public void setLocation(Location l) { W.emit("npcLocation", name, W.loc(l)); location = l; }
    private boolean walks, pathBound, respawn = true;
    private int walkRadius;
    public boolean isWalks() { return walks; }
    public void setWalks(boolean walks) { W.emit("npcWalks", name, walks); this.walks = walks; }
    public boolean isPathBoundMovement() { return pathBound; }
    public void setPathBoundMovement(boolean b) { W.emit("npcPathBound", name, b); pathBound = b; }
    public boolean isRespawn() { return respawn; }
    public void setRespawn(boolean b) { W.emit("npcRespawn", name, b); respawn = b; }
    public int getWalkRadius() { return walkRadius; }
    public void setWalkRadius(int r) { W.emit("npcWalkRadius", name, r); walkRadius = r; }
    public void init() { W.emit("npcInit", name); }
    public void clear() { W.emit("npcClear", name); }
    public void sendChat(String text) { W.emit("npcChat", name, text); }
    public final WalkingQueue walkingQueue = new WalkingQueue();
    public WalkingQueue getWalkingQueue() { return walkingQueue; }
    public final class WalkingQueue {
        public void reset() { W.emit("npcWalkReset", name); }
        public void addPath(int x, int y, boolean run) { W.emit("npcPath", name, x, y, run); }
    }
}
