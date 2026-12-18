package core.game.node.entity.npc;

import core.game.node.entity.Entity;
import core.game.world.map.Location;
import oracle.W;

/** Adapter: NPC.create, init, setRespawn and clear are recorded; isActive is the case's "npc_active". */
public class NPC extends Entity {
    public NPC(int id, Location location) {
        super("npc", id, location);
    }

    public static NPC create(int id, Location location) {
        W.emit("npc_create", id, W.loc(location));
        return new NPC(id, location);
    }

    public void init() {
        W.emit("npc_init", name);
    }

    public void setRespawn(boolean respawn) {
        W.emit("npc_respawn", name, respawn);
    }

    @Override
    public boolean isActive() {
        return Boolean.TRUE.equals(W.state.get("npc_active"));
    }

    public void clear() {
        W.emit("npc_clear", name);
    }
}
