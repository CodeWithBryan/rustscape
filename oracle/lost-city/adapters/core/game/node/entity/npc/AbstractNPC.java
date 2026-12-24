package core.game.node.entity.npc;

import core.game.world.map.Location;
import oracle.W;

/** Adapter: AbstractNPC's constructor, respawn flag (recorded when set) and abstract members. Not a port. */
public abstract class AbstractNPC extends NPC {
    public AbstractNPC(int id, Location location) { super(id, location); }
    public boolean isRespawn() { throw new IllegalStateException("AbstractNPC.isRespawn is not modelled"); }
    public void setRespawn(boolean r) { W.emit("npcRespawn", W.name(this), r); }
    public abstract AbstractNPC construct(int id, Location location, Object... objects);
    public abstract int[] getIds();
}
