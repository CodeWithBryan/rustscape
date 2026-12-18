package core.game.node.entity.player;

import core.game.component.Component;
import core.game.node.entity.Entity;
import core.game.world.map.Location;
import oracle.W;

/** Adapter: the player "p": its location, lifepoints, familiar and free slots are the case's; the interface manager
 * and packet dispatch are recorded. */
public final class Player extends Entity {
    public Player() {
        super("p", -1, null);
    }

    @Override
    public Location getLocation() {
        return W.toLoc(W.state.get("at"));
    }

    public Skills getSkills() {
        return new Skills();
    }

    public FamiliarManager getFamiliarManager() {
        return new FamiliarManager();
    }

    public InterfaceManager getInterfaceManager() {
        return new InterfaceManager();
    }

    public PacketDispatch getPacketDispatch() {
        return new PacketDispatch();
    }

    public Inventory getInventory() {
        return new Inventory();
    }

    public final class Skills {
        public int getLifepoints() {
            return W.num(W.state.get("hp"));
        }
    }

    public final class FamiliarManager {
        public boolean hasFamiliar() {
            return Boolean.TRUE.equals(W.state.get("familiar"));
        }
    }

    public final class Inventory {
        public int freeSlots() {
            return W.num(W.state.get("free"));
        }
    }

    public final class InterfaceManager {
        public void openOverlay(Component c) {
            W.emit("open_overlay", name, c.getId(), c.getCloseEvent() != null);
            W.overlay = c;
        }

        public boolean close() {
            W.emit("close", name);
            return true;
        }

        public void closeOverlay() {
            W.emit("close_overlay", name);
        }

        public void removeTabs(int... tabs) {
            W.emit("remove_tabs", name, W.ints(tabs));
        }

        public void restoreTabs() {
            W.emit("restore_tabs", name);
        }
    }

    public final class PacketDispatch {
        public void sendMessage(String text) {
            W.emit("message", name, text);
        }

        public void sendMessages(String... lines) {
            W.emit("messages", name, W.strings(lines));
        }
    }
}
