package core.game.node.entity.player;

import core.game.node.entity.Entity;
import core.game.world.map.Location;
import oracle.Inv;
import oracle.W;

/** Adapter: a declared player (players.<name> of the case state). */
public class Player extends Entity {
    public Player(String name) {
        super(name, -1, null);
    }

    @Override
    public Location getLocation() {
        return W.toLoc(W.player(name).get("loc"));
    }

    public Inv getInventory() {
        return new Inv(name);
    }

    public InterfaceManager getInterfaceManager() {
        return new InterfaceManager(name);
    }

    /** The interface manager's closeSingleTab, recorded. */
    public static final class InterfaceManager {
        private final String name;

        InterfaceManager(String name) {
            this.name = name;
        }

        public void closeSingleTab() {
            W.emit("closeSingleTab", name);
        }
    }
}
