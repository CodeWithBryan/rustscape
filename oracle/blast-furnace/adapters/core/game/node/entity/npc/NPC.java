package core.game.node.entity.npc;

import core.game.node.entity.Entity;
import core.game.world.map.Location;
import oracle.W;

/** Adapter: NPC.create, setWalks, init and clear recorded; each NPC labelled in creation order. */
public class NPC extends Entity {
    private boolean walks = true;

    protected NPC(int id, Location location) {
        super(W.nextNpc(), id, location);
    }

    public static NPC create(int id, Location location) {
        return new NPC(id, location);
    }

    public boolean isWalks() {
        return walks;
    }

    public void setWalks(boolean walks) {
        this.walks = walks;
    }

    public void init() {
        W.emit("npc", name, id, W.loc(location), walks);
    }

    public void clear() {
        W.emit("npcClear", name);
    }

    public void moveTo(Location l) {
        location = l;
    }
}
