package core.game.node.entity.npc;

import core.game.world.map.Location;
import oracle.W;

/** Adapter: AbstractNPC's respawn and aggressive flags (recorded when set) and its abstract members. Not a port. */
public abstract class AbstractNPC extends NPC {
    private boolean respawn = true, aggressive;
    public AbstractNPC(int id, Location location) { super(id, location); }
    public boolean isRespawn() { return respawn; }
    public void setRespawn(boolean r) { respawn = r; W.emit("npcRespawn", W.name(this), r); }
    public boolean isAggressive() { return aggressive; }
    public void setAggressive(boolean a) { aggressive = a; W.emit("npcAggressive", W.name(this), a); }
    public abstract AbstractNPC construct(int id, Location location, Object... objects);
    public abstract int[] getIds();
}
