package core.game.node.entity.player;
import core.game.component.Component;
import core.game.node.entity.Entity;
import core.game.node.item.Item;
import core.game.world.map.Location;
import oracle.W;
/** Adapter: the one player of a case (labelled "player"); every call the Demon Slayer classes make is recorded. */
public final class Player extends Entity {
    private final core.game.node.entity.player.link.quest.QuestRepository quests = new core.game.node.entity.player.link.quest.QuestRepository();
    private final core.game.dialogue.DialogueInterpreter interpreter = new core.game.dialogue.DialogueInterpreter();
    private final Container inventory = new Container("inv", "inv");
    private final Container equipment = new Container("worn", "worn");
    private final InterfaceManager interfaces = new InterfaceManager();
    @Override public int getId() { return 0; }
    public core.game.node.entity.player.link.quest.QuestRepository getQuestRepository() { return quests; }
    public core.game.dialogue.DialogueInterpreter getDialogueInterpreter() { return interpreter; }
    public Container getInventory() { return inventory; }
    public Container getEquipment() { return equipment; }
    public InterfaceManager getInterfaceManager() { return interfaces; }
    /** The case's "loc" ([x, y, z]), a plain read. */
    @Override public Location getLocation() { return W.location("loc"); }
    /** setLocation: recorded, and the case's "loc" moves. */
    @SuppressWarnings("unchecked")
    public void setLocation(Location l) { W.emit("setLocation", W.label(this), W.label(l)); W.state.put("loc", W.label(l)); }
    public static final class InterfaceManager {
        public void openOverlay(Component c) { W.emit("openOverlay", c.getId()); }
        public void closeOverlay() { W.emit("closeOverlay"); }
        public boolean close() { W.emit("interfaceClose"); return true; }
        public void restoreTabs() { W.emit("restoreTabs"); }
    }
    /** A container over the case's list of ids. */
    public static final class Container {
        private final String key, tag;
        Container(String key, String tag) { this.key = key; this.tag = tag; }
        private org.json.simple.JSONArray items() {
            org.json.simple.JSONArray a = (org.json.simple.JSONArray) W.state.get(key);
            if (a == null) { a = new org.json.simple.JSONArray(); putItems(a); }
            return a;
        }
        @SuppressWarnings("unchecked")
        private void putItems(org.json.simple.JSONArray a) { W.state.put(key, a); }
        private int count(int id) { int n = 0; for (Object o : items()) if (((Number) o).intValue() == id) n++; return n; }
        public boolean containsItem(Item item) { W.emit(tag + "ContainsItem", item.getId(), item.getAmount()); return count(item.getId()) >= item.getAmount(); }
        /** remove(Item...): each item removed in turn (false when one is missing), as the original's loop. */
        public boolean remove(Item... all) {
            boolean removedAll = true;
            for (Item item : all) {
                W.emit(tag + "Remove", item.getId(), item.getAmount());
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
