package core.game.node.entity.player;

import core.game.node.entity.Entity;
import core.game.world.map.Location;
import oracle.W;

/** Adapter: the case's player "p": its declared location ("at"), familiar ("familiar") and interface manager. */
public class Player extends Entity {
    public Player() {
        super("p", -1, null);
    }

    @Override
    public Location getLocation() {
        return W.toLoc(W.state.get("at"));
    }

    public FamiliarManager getFamiliarManager() {
        return new FamiliarManager();
    }

    public InterfaceManager getInterfaceManager() {
        return new InterfaceManager();
    }

    /** hasFamiliar(): recorded, the case's "familiar". */
    public static final class FamiliarManager {
        public boolean hasFamiliar() {
            W.emit("has_familiar", "p");
            return Boolean.TRUE.equals(W.state.get("familiar"));
        }
    }

    /** removeTabs and restoreTabs, recorded. */
    public static final class InterfaceManager {
        public void removeTabs(int... tabs) {
            W.emit("remove_tabs", "p", W.ints(tabs));
        }

        public void restoreTabs() {
            W.emit("restore_tabs", "p");
        }
    }
}
