package core.game.node.entity.npc;

import core.game.world.map.Location;

/** Adapter: AbstractNPC's constructors, construct and getIds. */
public abstract class AbstractNPC extends NPC {
    public AbstractNPC(int id, Location location) {
        super(id, location);
    }

    public AbstractNPC(int id, Location location, boolean autowalk) {
        super(id, location);
    }

    public abstract AbstractNPC construct(int id, Location location, Object... objects);

    public abstract int[] getIds();
}
