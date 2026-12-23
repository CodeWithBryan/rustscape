package core.game.node.entity.player;
import core.game.container.Container;
import core.game.dialogue.DialogueInterpreter;
import core.game.node.entity.Entity;
import core.game.node.entity.player.link.quest.QuestRepository;
import core.game.world.map.Location;
import oracle.W;
import org.json.simple.JSONObject;
/**
 * Adapter: one case player (its index); every read and call is recorded and answered from the declared state. The
 * attributes are the case's "attrs" (keys without "/save:", as GameAttributes stores them).
 */
public final class Player extends Entity {
    public final int index;
    private final Container inventory;
    private final PacketDispatch packetDispatch = new PacketDispatch();
    private final DialogueInterpreter dialogueInterpreter;
    private final QuestRepository questRepository;
    private final GameAttributes gameAttributes = new GameAttributes();
    public Player(int index) {
        this.index = index;
        inventory = new Container(this);
        dialogueInterpreter = new DialogueInterpreter(this);
        questRepository = new QuestRepository(this);
    }
    @Override public Object who() { return index; }
    @Override public int getId() { return 0; }
    public Container getInventory() { return inventory; }
    public PacketDispatch getPacketDispatch() { return packetDispatch; }
    public DialogueInterpreter getDialogueInterpreter() { return dialogueInterpreter; }
    public QuestRepository getQuestRepository() { return questRepository; }
    public GameAttributes getGameAttributes() { return gameAttributes; }
    @Override public Location getLocation() {
        W.emit("location", index);
        return W.location(W.player(index).get("location"));
    }
    private JSONObject attrs() {
        JSONObject a = (JSONObject) W.player(index).get("attrs");
        if (a == null) { a = new JSONObject(); putState("attrs", a); }
        return a;
    }
    @SuppressWarnings("unchecked")
    private void putState(String key, Object value) { W.player(index).put(key, value); }
    private static String bare(String key) { return key.replace("/save:", ""); }
    /** A declared value as the original's stored object: JSON numbers are Integers. */
    private static Object stored(Object v) { return v instanceof Number ? (Object) ((Number) v).intValue() : v; }
    @SuppressWarnings("unchecked")
    public <T> T getAttribute(String key, T fail) {
        W.emit("getAttribute", index, key);
        Object v = attrs().get(bare(key));
        return v == null ? fail : (T) stored(v);
    }
    @SuppressWarnings("unchecked")
    public void setAttribute(String key, Object value) {
        W.emit("setAttribute", index, key, value);
        attrs().put(key.startsWith("/save:") ? key.substring(6) : key, value);
    }
    public void removeAttribute(String key) {
        W.emit("removeAttribute", index, key);
        attrs().remove(key);
    }
    /** Entity.incrementAttribute(key, amount): attributes.setAttribute(key, attributes.getAttribute(key, 0) + amount). */
    @SuppressWarnings("unchecked")
    public void incrementAttribute(String key, int amount) {
        W.emit("incrementAttribute", index, key, amount);
        Object v = attrs().get(bare(key));
        int now = v == null ? 0 : ((Number) v).intValue();
        attrs().put(key.startsWith("/save:") ? key.substring(6) : key, (long) (now + amount));
    }

    public final class PacketDispatch {
        public void sendMessage(String message) { W.emit("dispatchMessage", index, message); }
    }
    /** player.getGameAttributes(): removeAttribute recorded as the GameAttributes call. */
    public final class GameAttributes {
        public void removeAttribute(String key) {
            W.emit("gameAttributesRemove", index, key);
            attrs().remove(key);
        }
    }
}
