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
 * attributes are the case's "attrs"; a stored Long is recorded as "millis+" its offset from the case's clock.
 */
public final class Player extends Entity {
    public final int index;
    private final Container inventory, bank;
    private final PacketDispatch packetDispatch = new PacketDispatch();
    private final DialogueInterpreter dialogueInterpreter;
    private final QuestRepository questRepository;
    public Player(int index) {
        this.index = index;
        inventory = new Container(this, "inventory");
        bank = new Container(this, "bank");
        dialogueInterpreter = new DialogueInterpreter(this);
        questRepository = new QuestRepository(this);
    }
    @Override public Object who() { return index; }
    @Override public int getId() { return 0; }
    public Container getInventory() { return inventory; }
    public Container getBank() { return bank; }
    public PacketDispatch getPacketDispatch() { return packetDispatch; }
    public DialogueInterpreter getDialogueInterpreter() { return dialogueInterpreter; }
    public QuestRepository getQuestRepository() { return questRepository; }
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
    /** A declared value as the original's stored object: a JSON integer is the default's type (Long for 0L). */
    private static Object stored(Object v, Object fail) {
        if (v instanceof Number) return fail instanceof Long ? (Object) ((Number) v).longValue() : (Object) ((Number) v).intValue();
        return v;
    }
    @SuppressWarnings("unchecked")
    public <T> T getAttribute(String key, T fail) {
        W.emit("getAttribute", index, key);
        Object v = attrs().get(key);
        return v == null ? fail : (T) stored(v, fail);
    }
    @SuppressWarnings("unchecked")
    public void setAttribute(String key, Object value) {
        W.emit("setAttribute", index, key, value instanceof Long ? W.stamp((Long) value) : value);
        attrs().put(key, value);
    }
    public final class PacketDispatch {
        public void sendMessage(String message) { W.emit("dispatchMessage", index, message); }
    }
}
