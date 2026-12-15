package core.game.node.entity.player;
import core.game.node.entity.Entity;
import core.game.node.entity.player.link.InterfaceManager;

import core.game.world.map.Location;
import core.game.world.update.flag.context.Animation;
import oracle.W;
/** Adapter: the player's location (the case's), its attributes and animation, recorded. */
public final class Player extends Entity {
    private final InterfaceManager interfaces = new InterfaceManager();
    private final core.game.node.entity.player.link.SavedData saved = new core.game.node.entity.player.link.SavedData();
    private final core.game.node.entity.player.link.PacketDispatch dispatch = new core.game.node.entity.player.link.PacketDispatch();
    private final core.game.node.entity.impl.Properties properties = new core.game.node.entity.impl.Properties();
    private final core.game.container.Container inventory = new core.game.container.Container();
    private final core.game.dialogue.DialogueInterpreter interpreter = new core.game.dialogue.DialogueInterpreter();
    public core.game.dialogue.DialogueInterpreter getDialogueInterpreter() { return interpreter; }
    public void lock(int ticks) { W.emit("lock", ticks); }
    public core.game.node.entity.player.link.SavedData getSavedData() { return saved; }
    public core.game.node.entity.player.link.PacketDispatch getPacketDispatch() { return dispatch; }
    public core.game.node.entity.impl.Properties getProperties() { return properties; }
    public core.game.container.Container getInventory() { return inventory; }
    @Override public int getId() { return 0; }
    @Override public Location getLocation() { return W.player(); }
    @Override public boolean animate(Animation animation) { W.emit("animate", animation.getId()); return true; }
    public InterfaceManager getInterfaceManager() { return interfaces; }
    public void setAttribute(String key, Object value) { W.emit("setAttribute", key, String.valueOf(value)); W.attributes.put(key, value); }
    @SuppressWarnings("unchecked")
    public <T> T getAttribute(String key) { W.emit("getAttribute", key); return (T) W.attributes.get(key); }
    public void removeAttribute(String key) { W.emit("removeAttribute", key); W.attributes.remove(key); }
}
