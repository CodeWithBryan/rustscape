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
        public boolean remove(Item item) { W.emit("inventoryRemove", item.getId()); return W.state.get("removes") == Boolean.TRUE; }
    }
    private final Recorder recorder = new Recorder();
    public Player() { this.id = -1; }
    public Skills getSkills() { return skills; }
    public AchievementDiaryManager getAchievementDiaryManager() { return achievementDiaryManager; }
    public SpellBookManager getSpellBookManager() { return spellBookManager; }
    public Recorder getWalkingQueue() { return recorder; }
    public Recorder getLocks() { return recorder; }
    public Recorder getPacketDispatch() { return recorder; }
    public Recorder getInventory() { return recorder; }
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
