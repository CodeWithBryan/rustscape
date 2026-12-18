package core.game.node.entity.player;

import core.game.node.entity.Entity;
import core.game.world.map.Location;

/** Adapter: a player answered from the case's "players" state by tag. */
public final class Player extends Entity {
    public Player(String tag) {
        this.tag = tag;
    }

    @Override
    public Location getLocation() {
        return oracle.W.toLoc(oracle.W.player(tag).get("at"));
    }

    public InterfaceManager getInterfaceManager() {
        return new InterfaceManager();
    }

    public PacketDispatch getPacketDispatch() {
        return new PacketDispatch();
    }

    public final class InterfaceManager {
        public boolean hasChatbox() {
            return oracle.W.flag(tag, "chatbox");
        }
    }

    public final class PacketDispatch {
        public void sendMessage(String text) {
            oracle.W.emit("message", tag, text);
        }
    }
}
