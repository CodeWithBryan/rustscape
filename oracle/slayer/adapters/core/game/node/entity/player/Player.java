package core.game.node.entity.player;

import core.game.event.EventHook;
import core.game.node.entity.Entity;
import core.game.node.entity.player.link.SpellBookManager;
import core.game.node.entity.player.link.diary.AchievementDiaryManager;
import core.game.node.entity.skill.Skills;
import core.game.node.entity.impl.Properties;
import oracle.W;

/** Adapter: the case's player. */
public final class Player extends Entity {
    public final AchievementDiaryManager achievementDiaryManager = new AchievementDiaryManager();
    private final Skills skills = new Skills(false);
    private final Properties properties = new Properties();
    private final SpellBookManager spellBookManager = new SpellBookManager();
    public Skills getSkills() { return skills; }
    public Properties getProperties() { return properties; }
    public AchievementDiaryManager getAchievementDiaryManager() { return achievementDiaryManager; }
    public SpellBookManager getSpellBookManager() { return spellBookManager; }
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
