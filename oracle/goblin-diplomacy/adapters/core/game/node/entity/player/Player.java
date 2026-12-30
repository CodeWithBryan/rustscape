package core.game.node.entity.player;
import core.game.node.entity.Entity;
import core.game.node.item.Item;
import core.game.node.scenery.Scenery;
import core.game.world.map.Location;
import core.game.world.update.flag.context.Animation;
import oracle.W;
/** Adapter: the one player of a case (labelled "player"); every call the Goblin Diplomacy classes make is recorded. */
public final class Player extends Entity {
    private final core.game.node.entity.player.link.quest.QuestRepository quests = new core.game.node.entity.player.link.quest.QuestRepository();
    private final core.game.dialogue.DialogueInterpreter interpreter = new core.game.dialogue.DialogueInterpreter();
    private final Container inventory = new Container();
    private final PacketDispatch packets = new PacketDispatch();
    private final EmoteManager emotes = new EmoteManager();
    @Override public int getId() { return 0; }
    public core.game.node.entity.player.link.quest.QuestRepository getQuestRepository() { return quests; }
    public core.game.dialogue.DialogueInterpreter getDialogueInterpreter() { return interpreter; }
    public Container getInventory() { return inventory; }
    public PacketDispatch getPacketDispatch() { return packets; }
    public EmoteManager getEmoteManager() { return emotes; }
    /** The case's "loc" ([x, y, z]), a plain read. */
    @Override public Location getLocation() {
        org.json.simple.JSONArray l = (org.json.simple.JSONArray) W.state.get("loc");
        return new Location(((Number) l.get(0)).intValue(), ((Number) l.get(1)).intValue(), ((Number) l.get(2)).intValue());
    }
    private org.json.simple.JSONObject attrs() {
        org.json.simple.JSONObject a = (org.json.simple.JSONObject) W.state.get("attrs");
        if (a == null) { a = new org.json.simple.JSONObject(); putAttrs(a); }
        return a;
    }
    @SuppressWarnings("unchecked")
    private void putAttrs(org.json.simple.JSONObject a) { W.state.put("attrs", a); }
    /** getAttribute(key, default): recorded, answered from the case's "attrs" (an Integer). */
    @SuppressWarnings("unchecked")
    public <T> T getAttribute(String key, T fail) {
        W.emit("getAttribute", key, fail);
        Object v = attrs().get(key);
        if (v instanceof Long) v = ((Long) v).intValue();
        return v == null ? fail : (T) v;
    }
    @SuppressWarnings("unchecked")
    public void setAttribute(String key, Object value) {
        W.emit("setAttribute", key, value);
        attrs().put(key, value instanceof Integer ? (long) (Integer) value : value);
    }
    public static final class PacketDispatch {
        public void sendMessage(String text) { W.emit("message", text); }
        /** The original flags the object's chunk: a null object fails (its getLocation read). */
        public void sendSceneryAnimation(Scenery object, Animation animation) {
            if (object == null) throw new NullPointerException();
            W.emit("sceneryAnimation", W.label(object), animation.getId());
        }
    }
    public static final class EmoteManager {
        public void unlock(core.game.node.entity.player.link.emote.Emotes emote) { W.emit("unlockEmote", emote.name()); }
    }
    /** The inventory over the case's list of ids "inv"; add fails while the case's "full" is true. */
    public static final class Container {
        private org.json.simple.JSONArray items() {
            org.json.simple.JSONArray a = (org.json.simple.JSONArray) W.state.get("inv");
            if (a == null) { a = new org.json.simple.JSONArray(); putItems(a); }
            return a;
        }
        @SuppressWarnings("unchecked")
        private void putItems(org.json.simple.JSONArray a) { W.state.put("inv", a); }
        private int count(int id) { int n = 0; for (Object o : items()) if (((Number) o).intValue() == id) n++; return n; }
        public boolean containsItem(Item item) { W.emit("invContainsItem", item.getId(), item.getAmount()); return count(item.getId()) >= item.getAmount(); }
        @SuppressWarnings("unchecked")
        public boolean add(Item item) {
            W.emit("invAdd", item.getId(), item.getAmount());
            if (Boolean.TRUE.equals(W.state.get("full"))) return false;
            items().add((long) item.getId());
            return true;
        }
        /** remove(Item...): each item removed in turn (false when one is missing), as the original's loop. */
        public boolean remove(Item... all) {
            org.json.simple.JSONArray ids = new org.json.simple.JSONArray();
            boolean removedAll = true;
            for (Item item : all) {
                W.emit("invRemove", item.getId(), item.getAmount());
                org.json.simple.JSONArray a = items();
                boolean gone = false;
                for (int i = 0; i < a.size(); i++) {
                    if (((Number) a.get(i)).intValue() == item.getId()) { a.remove(i); gone = true; break; }
                }
                if (!gone) removedAll = false;
            }
            return removedAll;
        }
    }
}
