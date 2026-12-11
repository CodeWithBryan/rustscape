package core.game.node.entity.npc;

import core.game.node.entity.Entity;
import core.game.world.map.Location;
import oracle.W;

/** The NPC members the behaviours reach. */
public class NPC extends Entity {
    public final int id;
    public NPCBehavior oracleBehavior;
    private boolean respawn = true;

    public NPC(String key, int id) { super(key); this.id = id; }

    /** NPC.create(id, location): a new NPC the driver names c0, c1, ... (its behaviour NPCBehavior.forId's). */
    public static NPC create(int id, Location location, Object... objects) {
        W.emit("create", id, location.getX(), location.getY(), location.getZ());
        NPC npc = new NPC("c" + W.created.size(), id);
        npc.oracleLocation = location;
        npc.oracleBehavior = id == 1614 ? new content.global.skill.slayer.DeathspawnBehavior() : new NPCBehavior();
        W.created.add(npc);
        W.nodes.put(npc.key, npc);
        return npc;
    }
    public boolean isRespawn() { return respawn; }
    public void setRespawn(boolean respawn) { W.emit("setRespawn", key, respawn); this.respawn = respawn; }
    public void init() { W.emit("init", key); }
    public NPCBehavior getBehavior() { W.emit("behavior", key); return oracleBehavior; }
}
