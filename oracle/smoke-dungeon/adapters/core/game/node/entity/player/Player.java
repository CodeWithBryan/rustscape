package core.game.node.entity.player;

import core.game.component.Component;
import core.game.node.entity.Entity;
import core.game.node.entity.combat.ImpactHandler;
import core.game.world.map.Location;
import oracle.W;
import org.json.simple.JSONObject;

/** Adapter: a named player of the case; its interfaces, locks and face mask are declared, its calls recorded. */
public class Player extends Entity {
    public final String name;
    public Player(String name) { this.name = name; }
    private JSONObject declared() { return W.player(name); }
    private boolean flag(String key) { return Boolean.TRUE.equals(declared().get(key)); }

    public final class Properties {
        public void setTeleportLocation(Location l) { W.emit("teleport", name, l.getX(), l.getY(), l.getZ()); }
    }
    public final class PacketDispatch {
        public void sendMessage(String message) { W.emit("message", name, message); }
    }
    public final class InterfaceManager {
        public boolean isOpened() { W.emit("isOpened", name); return flag("opened"); }
        public boolean hasChatbox() { W.emit("hasChatbox", name); return flag("chatbox"); }
        public void openOverlay(Component c) { W.emit("openOverlay", name, c.id); }
        public void closeOverlay() { W.emit("closeOverlay", name); }
    }
    public final class Locks {
        public boolean isMovementLocked() { W.emit("isMovementLocked", name); return flag("movementLocked"); }
    }
    public Properties getProperties() { return new Properties(); }
    public PacketDispatch getPacketDispatch() { return new PacketDispatch(); }
    public InterfaceManager getInterfaceManager() { return new InterfaceManager(); }
    public Locks getLocks() { return new Locks(); }
    public ImpactHandler getImpactHandler() { return new ImpactHandler(this); }
    public void sendChat(String text) { W.emit("sendChat", name, text); }

    @SuppressWarnings("unchecked")
    public void setAttribute(String key, Object value) {
        W.emit("setAttribute", name, key, value);
        ((JSONObject) declared().get("attributes")).put(key, value);
    }
    @SuppressWarnings("unchecked")
    public <T> T getAttribute(String key, T fail) {
        W.emit("getAttribute", name, key, fail);
        Object v = ((JSONObject) declared().get("attributes")).get(key);
        if (v instanceof Long) v = ((Long) v).intValue();
        return v == null ? fail : (T) v;
    }
    @Override
    public void removeAttribute(String key) {
        W.emit("removeAttribute", name, key);
        ((JSONObject) declared().get("attributes")).remove(key);
    }
}
