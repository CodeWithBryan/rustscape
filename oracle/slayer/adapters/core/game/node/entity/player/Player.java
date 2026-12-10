package core.game.node.entity.player;

import core.game.event.EventHook;
import core.game.node.entity.Entity;
import core.game.node.entity.player.link.SpellBookManager;
import core.game.node.entity.player.link.diary.AchievementDiaryManager;
import core.game.node.entity.skill.Skills;
import core.game.node.item.Item;
import oracle.W;

/** Adapter: the case's player. */
public final class Player extends Entity {
    public final AchievementDiaryManager achievementDiaryManager = new AchievementDiaryManager();
    private final Skills skills = new Skills(false);
    private final SpellBookManager spellBookManager = new SpellBookManager();
    public static final class Recorder {
        public void reset() { W.emit("resetWalking"); }
        public void lockMovement(int ticks) { W.emit("lockMovement", ticks); }
        public void sendMessage(String message) { W.emit("message", message); }
        public boolean remove(Item item) {
            W.emit("inventoryRemove", item.getId());
            Object fails = W.state.get("removeFails");
            if (fails != null && ((org.json.simple.JSONArray) fails).contains((long) item.getId())) return false;
            return W.state.get("removes") == Boolean.TRUE;
        }
        public int freeSlots() { W.emit("freeSlots"); return W.number("freeSlots"); }
        public boolean add(Item item, Player player) { W.emit("inventoryAdd", item.getId(), item.getAmount(), true); return W.state.get("adds") == Boolean.TRUE; }
        public boolean containsItem(Item item) { W.emit("equipmentContains", item.getId()); return W.equipped(item.getId()); }
        public Item replace(Item item, int slot) { W.emit("inventoryReplace", item.getId(), slot); return null; }
        public boolean add(Item item) { W.emit("inventoryAdd", item.getId(), item.getAmount(), false); return W.state.get("adds") == Boolean.TRUE; }
        public boolean containItems(int... ids) { W.emit("containItems", W.intList(ids)); return W.state.get("contains") == Boolean.TRUE; }
        public void sendString(String text, int interfaceId, int child) { W.emit("sendString", text, interfaceId, child); }
        public void sendInterfaceConfig(int interfaceId, int child, boolean hidden) { W.emit("interfaceConfig", interfaceId, child, hidden); }
    }
    private final Recorder recorder = new Recorder();
    public Player() { this.id = -1; }
    private final core.game.node.entity.player.link.InterfaceManager interfaceManager = new core.game.node.entity.player.link.InterfaceManager(this);
    private final core.game.node.entity.player.link.quest.QuestRepository questRepository = new core.game.node.entity.player.link.quest.QuestRepository();
    public core.game.node.entity.player.link.InterfaceManager getInterfaceManager() { return interfaceManager; }
    public core.game.node.entity.player.link.quest.QuestRepository getQuestRepository() { return questRepository; }
    public boolean isAdmin() { W.emit("isAdmin"); return W.state.get("admin") == Boolean.TRUE; }
    public void lock(int ticks) { W.emit("lock", ticks); }
    public Skills getSkills() { return skills; }
    public AchievementDiaryManager getAchievementDiaryManager() { return achievementDiaryManager; }
    public SpellBookManager getSpellBookManager() { return spellBookManager; }
    public Recorder getWalkingQueue() { return recorder; }
    public Recorder getLocks() { return recorder; }
    public Recorder getPacketDispatch() { return recorder; }
    public Recorder getInventory() { return recorder; }
    public Recorder getEquipment() { return recorder; }
    public void setAttribute(String key, Object value) { W.emit("setAttribute", key); W.attributes.put(key, value); }
    public void sendMessage(String message) { W.emit("message", message); }
    @SuppressWarnings("unchecked")
    public void sendMessages(String... messages) {
        org.json.simple.JSONArray all = new org.json.simple.JSONArray();
        for (String m : messages) all.add(m);
        W.emit("messages", all);
    }
    public <T extends core.game.event.Event> void hook(Class<T> event, EventHook<T> hook) {
        W.emit("hook", event.getSimpleName());
        W.hook = hook;
    }
}
