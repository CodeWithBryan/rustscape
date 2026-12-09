package core.game.node.entity.npc;

/** Adapter: an NPC by id; FarmingPatchZone's spawn calls are recorded. */
public class NPC extends core.game.node.entity.Entity {
    private final int id;
    public NPC(int id) { this.id = id; }
    @Override public int getId() { return id; }
    @Override public core.game.world.map.Location getLocation() { return super.getLocation(); }
    public void setLocation(core.game.world.map.Location location) { oracle.W.emit("npcLocation", id); }
    public void init() { oracle.W.emit("npcInit", id); }
    public void moveStep() { oracle.W.emit("npcMoveStep", id); }
    public boolean face(core.game.node.entity.Entity entity) {
        oracle.W.emit("npcFace", id, oracle.W.zoneIndex(entity));
        return true;
    }
}
