package core.game.node.entity.player;
import core.game.node.entity.impl.PulseType;
import core.game.node.entity.skill.Skills;
import core.game.system.task.Pulse;
import core.game.world.update.flag.context.Animation;
import java.util.HashMap;
import kotlin.Unit;
import kotlin.jvm.functions.Function1;
// The case's player; every member the sources call is recorded.
public class Player extends core.game.node.entity.Entity {
    public final class Dispatch {
        public void sendMessage(String message) { oracle.W.emit("message", message); }
        // sendMessages(String...) is pinned: one sendMessage per message, in order.
        public void sendMessages(final String... messages) { for (String message : messages) sendMessage(message); }
        // sendSceneryAnimation(object, animation) is the global form (the three-argument form with global true calls it).
        public void sendSceneryAnimation(core.game.node.scenery.Scenery object, Animation animation) { sendSceneryAnimation(object, animation, true); }
        public void sendSceneryAnimation(core.game.node.scenery.Scenery object, Animation animation, boolean global) {
            oracle.W.emit("scenery_animation", object.getId(), oracle.W.loc(object.getLocation()), oracle.W.anim(animation), global);
        }
    }
    public final class Looks {
        public void setAnimations(Animation animation) { oracle.W.emit("render", animation.getId()); }
        public void setAnimations() { oracle.W.emit("render", (Object) null); }
        public void sync() { oracle.W.emit("sync"); }
        public void setDefaultAnimations() { oracle.W.emit("default_animations"); }
    }
    public final class Settings {
        public void setRunEnergy(double energy) { oracle.W.emit("run_energy", oracle.W.bits(energy)); }
        // The werewolf zipline's weight read: the case's "weight" (else 0).
        public double getWeight() {
            oracle.W.emit("weight");
            Object w = oracle.W.state.get("weight");
            return w == null ? 0.0 : ((Number) w).doubleValue();
        }
    }
    // The containers BarbarianGuardDialogue compiles against (never run).
    public final class Items {
        // AgilityPyramidCourse's add(item, player) is recorded and answered true.
        public boolean add(Object item, Player player) {
            oracle.W.emit("inventory_add", ((core.game.node.Node) item).getId());
            return true;
        }
        public boolean remove(Object item) { return true; }
        public boolean containsItem(Object item) { return false; }
        // The arena's and the ticket exchange's calls, recorded: add answers the case's "add" (else true), the others
        // compare with the case's "tickets".
        public boolean add(core.game.node.item.Item... items) {
            for (core.game.node.item.Item item : items) oracle.W.emit("inventory_add", item.getId(), item.getAmount());
            return !Boolean.FALSE.equals(oracle.W.state.get("add"));
        }
        public boolean contains(int id, int amount) {
            oracle.W.emit("inventory_contains", id, amount);
            return oracle.W.tickets() >= amount;
        }
        public boolean containsItem(core.game.node.item.Item item) {
            oracle.W.emit("inventory_contains_item", item.getId(), item.getAmount());
            return oracle.W.tickets() >= item.getAmount();
        }
        // freeSlots(): recorded, the case's "free" (else 28).
        public int freeSlots() {
            oracle.W.emit("free_slots");
            Object free = oracle.W.state.get("free");
            return free == null ? 28 : ((Number) free).intValue();
        }
        public boolean remove(core.game.node.item.Item item) {
            oracle.W.emit("inventory_remove", item.getId(), item.getAmount());
            return !Boolean.FALSE.equals(oracle.W.state.get("remove"));
        }
    }
    private final Items items = new Items();
    // getSavedData().getActivityData()'s topGrabbed: recorded, the case's "top".
    public final class ActivityData {
        public boolean isTopGrabbed() {
            oracle.W.emit("top_grabbed");
            return Boolean.TRUE.equals(oracle.W.state.get("top"));
        }
        public void setTopGrabbed(boolean grabbed) { oracle.W.emit("set_top_grabbed", grabbed); }
    }
    public final class SavedData {
        private final ActivityData activity = new ActivityData();
        public ActivityData getActivityData() { return activity; }
    }
    private final SavedData savedData = new SavedData();
    public SavedData getSavedData() { return savedData; }
    private final core.game.dialogue.DialogueInterpreter interpreter = new core.game.dialogue.DialogueInterpreter();
    public Items getInventory() { return items; }
    public Items getBank() { return items; }
    public core.game.dialogue.DialogueInterpreter getDialogueInterpreter() { return interpreter; }
    private final core.game.node.entity.player.link.diary.AchievementDiaryManager diaries = new core.game.node.entity.player.link.diary.AchievementDiaryManager();
    public core.game.node.entity.player.link.diary.AchievementDiaryManager getAchievementDiaryManager() { return diaries; }
    private final Skills skills = new Skills();
    private final Dispatch dispatch = new Dispatch();
    private final Looks looks = new Looks();
    private final Settings settings = new Settings();
    /** put and remove are recorded; the listeners are kept for the driver's "logout". */
    public final HashMap<String, Function1<Player, Unit>> logoutListeners = new HashMap<String, Function1<Player, Unit>>() {
        @Override public Function1<Player, Unit> put(String key, Function1<Player, Unit> value) {
            oracle.W.emit("logout_put", key);
            return super.put(key, value);
        }
        @Override public Function1<Player, Unit> remove(Object key) {
            oracle.W.emit("logout_remove", key);
            return super.remove(key);
        }
    };
    private final core.game.node.entity.player.link.InterfaceManager interfaceManager = new core.game.node.entity.player.link.InterfaceManager();
    public core.game.node.entity.player.link.InterfaceManager getInterfaceManager() { return interfaceManager; }
    public Skills getSkills() { return skills; }
    // The skullball's reads: the case's "male" (else true) and "username" (else "p").
    public boolean isMale() {
        oracle.W.emit("is_male");
        return !Boolean.FALSE.equals(oracle.W.state.get("male"));
    }
    public String getUsername() {
        oracle.W.emit("username");
        Object u = oracle.W.state.get("username");
        return u == null ? "p" : (String) u;
    }
    // Player.sendMessage is sendMessages(message): the packet dispatch's, recorded.
    public void sendMessage(String message) { dispatch.sendMessage(message); }
    // Player.sendMessages is the packet dispatch's.
    public void sendMessages(String... messages) { dispatch.sendMessages(messages); }
    public void debug(String text) { oracle.W.emit("debug", text); }
    /** The quest repository's isComplete, answered from the case's "quests". */
    public final class Quests {
        public boolean isComplete(content.data.Quests quest) {
            oracle.W.emit("quest_complete", quest.name());
            return oracle.W.quest(quest.name());
        }
    }
    private final Quests quests = new Quests();
    public Quests getQuestRepository() { return quests; }
    public Dispatch getPacketDispatch() { return dispatch; }
    public Looks getAppearance() { return looks; }
    public Settings getSettings() { return settings; }
    @SuppressWarnings("unchecked")
    public <T> T getExtension(Class<?> clazz) {
        oracle.W.emit("get_extension");
        return (T) oracle.W.extension;
    }
    public void addExtension(Class<?> clazz, Object instance) {
        oracle.W.emit("add_extension", instance == null ? null : instance.getClass().getName());
        oracle.W.extension = instance;
    }
}
