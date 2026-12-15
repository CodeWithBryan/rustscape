package core.game.node.entity.npc;

import core.game.world.map.Location;
import oracle.W;

/**
 * Adapter: AbstractNPC's constructor, construct and getIds as the original declares them; the base
 * handleTickActions (NPC's: walking, aggression, ...) is recorded as "npcTick", not run.
 */
public abstract class AbstractNPC extends NPC {
    public AbstractNPC(int id, Location location) {
        super(id, location);
    }

    public abstract AbstractNPC construct(int id, Location location, Object... objects);

    public abstract int[] getIds();

    public void handleTickActions() {
        W.emit("npcTick", name);
    }
}
