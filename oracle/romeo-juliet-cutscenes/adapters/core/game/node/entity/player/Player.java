package core.game.node.entity.player;
import core.game.node.entity.Entity;
import core.game.node.item.Item;
import core.game.world.map.Location;
import oracle.W;
/** Adapter: the one player of a case (labelled "player"); every call the Romeo & Juliet classes make is recorded. */
public final class Player extends Entity {
    private final core.game.node.entity.player.link.quest.QuestRepository quests = new core.game.node.entity.player.link.quest.QuestRepository();
    private final core.game.dialogue.DialogueInterpreter interpreter = new core.game.dialogue.DialogueInterpreter();
    private final Container inventory = new Container("inv");
    private final Container bank = new Container("bank");
    private final PacketDispatch packets = new PacketDispatch();
    @Override public int getId() { return 0; }
    public core.game.node.entity.player.link.quest.QuestRepository getQuestRepository() { return quests; }
    public core.game.dialogue.DialogueInterpreter getDialogueInterpreter() { return interpreter; }
    public Container getInventory() { return inventory; }
    public Container getBank() { return bank; }
    public PacketDispatch getPacketDispatch() { return packets; }
    /** The case's "name", a plain read. */
    public String getUsername() { return (String) W.state.get("name"); }
    /** The case's "loc" ([x, y, z]), a plain read. */
    @Override public Location getLocation() {
        org.json.simple.JSONArray l = (org.json.simple.JSONArray) W.state.get("loc");
        return new Location(((Number) l.get(0)).intValue(), ((Number) l.get(1)).intValue(), ((Number) l.get(2)).intValue());
    }
    public static final class PacketDispatch {
        public void sendMessage(String text) { W.emit("message", text); }
    }
    /** A container over the case's list of ids ("inv" or "bank"); add fails while the case's "full" is true. */
    public static final class Container {
        private final String key;
        Container(String key) { this.key = key; }
        private org.json.simple.JSONArray items() {
            org.json.simple.JSONArray a = (org.json.simple.JSONArray) W.state.get(key);
            if (a == null) { a = new org.json.simple.JSONArray(); putItems(a); }
            return a;
        }
        @SuppressWarnings("unchecked")
        private void putItems(org.json.simple.JSONArray a) { W.state.put(key, a); }
        private int count(int id) { int n = 0; for (Object o : items()) if (((Number) o).intValue() == id) n++; return n; }
        public boolean contains(int id, int amount) { W.emit(key + "Contains", id, amount); return count(id) >= amount; }
        public boolean containsItem(Item item) { W.emit(key + "ContainsItem", item.getId(), item.getAmount()); return count(item.getId()) >= item.getAmount(); }
        @SuppressWarnings("unchecked")
        public boolean add(Item item) {
            W.emit(key + "Add", item.getId(), item.getAmount());
            if (Boolean.TRUE.equals(W.state.get("full"))) return false;
            items().add((long) item.getId());
            return true;
        }
        public boolean remove(Item item) {
            W.emit(key + "Remove", item.getId(), item.getAmount());
            org.json.simple.JSONArray a = items();
            for (int i = 0; i < a.size(); i++) {
                if (((Number) a.get(i)).intValue() == item.getId()) { a.remove(i); return true; }
            }
            return false;
        }
    }
}
