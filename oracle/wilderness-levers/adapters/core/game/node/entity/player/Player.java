package core.game.node.entity.player;
import core.game.dialogue.DialogueInterpreter;
import core.game.node.entity.impl.Properties;
import core.game.node.entity.player.link.*;
import core.game.system.timer.TimerManager;
import core.game.world.map.Location;
import core.game.world.update.flag.context.Animation;
import oracle.W;
/** Adapter: the members these classes call over the case's declared state; calls are recorded. */
public class Player extends core.game.node.entity.Entity {
    public TimerManager timers = new TimerManager();
    private final PacketDispatch dispatch = new PacketDispatch();
    private final TeleportManager teleporter = new TeleportManager();
    private final SavedData saved = new SavedData();
    private final SkullManager skull = new SkullManager();
    private final Properties properties = new Properties();
    private final InterfaceManager interfaces = new InterfaceManager();
    private final DialogueInterpreter interpreter = new DialogueInterpreter(this);
    @Override public Location getLocation() { return W.player; }
    public void lock(int ticks) { W.emit("lock", ticks); }
    public boolean animate(Animation animation) { W.emit("animate", animation.getId()); return true; }
    public PacketDispatch getPacketDispatch() { return dispatch; }
    public TeleportManager getTeleporter() { return teleporter; }
    public SavedData getSavedData() { return saved; }
    public SkullManager getSkullManager() { return skull; }
    public Properties getProperties() { return properties; }
    public InterfaceManager getInterfaceManager() { return interfaces; }
    public DialogueInterpreter getDialogueInterpreter() { return interpreter; }
    public void teleport(Location location) { getProperties().setTeleportLocation(location); }
    @SuppressWarnings("unchecked")
    public <T> T getAttribute(String key, T fail) {
        W.emit("getAttribute", key);
        Object v = W.attributes.get(key);
        return v == null ? fail : (T) v;
    }
    public void setAttribute(String key, Object value) {
        W.emit("setAttribute", key, value);
        W.attributes.put(key, value);
    }
}
