package core.game.node.entity.player;
import core.game.component.Component;
import core.game.container.Container;
import core.game.dialogue.DialogueInterpreter;
import core.game.node.entity.Entity;
import core.game.node.entity.player.link.QuestData;
import core.game.node.entity.player.link.diary.DiaryType;
import core.game.node.entity.player.link.quest.QuestRepository;
import core.game.node.scenery.Scenery;
import core.game.world.map.Location;
import core.game.world.update.flag.context.Animation;
import oracle.W;
import org.json.simple.JSONObject;
/**
 * Adapter: one case player (its index); every read and call is recorded and answered from the declared state: the
 * location, the inventory and bank ("inventory", "bank": id -> amount), the attributes ("attrs"), the saved Dragon
 * Slayer data ("ds", nine flags, and "planks").
 */
public final class Player extends Entity {
    public final int index;
    private final Container inventory, bank;
    private final PacketDispatch packetDispatch = new PacketDispatch();
    private final DialogueInterpreter dialogueInterpreter;
    private final QuestRepository questRepository;
    private final SavedData savedData = new SavedData();
    private final AchievementDiaryManager diaries = new AchievementDiaryManager();
    private final InterfaceManager interfaces = new InterfaceManager();
    public Player(int index) {
        this.index = index;
        inventory = new Container(this, "inventory");
        bank = new Container(this, "bank");
        dialogueInterpreter = new DialogueInterpreter(this);
        questRepository = new QuestRepository(this);
    }
    @Override public Object who() { return index; }
    @Override public int getId() { return 0; }
    @Override public String getName() { W.emit("name", index); return "player" + index; }
    public Container getInventory() { return inventory; }
    public Container getBank() { return bank; }
    public PacketDispatch getPacketDispatch() { return packetDispatch; }
    public DialogueInterpreter getDialogueInterpreter() { return dialogueInterpreter; }
    public QuestRepository getQuestRepository() { return questRepository; }
    public SavedData getSavedData() { return savedData; }
    public AchievementDiaryManager getAchievementDiaryManager() { return diaries; }
    public InterfaceManager getInterfaceManager() { return interfaces; }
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
    private static Object stored(Object v) { return v instanceof Number ? (Object) ((Number) v).intValue() : v; }
    @SuppressWarnings("unchecked")
    public <T> T getAttribute(String key, T fail) {
        W.emit("getAttribute", index, key);
        Object v = attrs().get(bare(key));
        return v == null ? fail : (T) stored(v);
    }

    public final class PacketDispatch {
        public void sendMessage(String message) { W.emit("dispatchMessage", index, message); }
        public void sendSceneryAnimation(Scenery object, Animation animation) {
            W.emit("sceneryAnimation", index, object == null ? null : object.who(), animation.getId());
            if (object == null) throw new NullPointerException();
        }
        public void sendString(String text, int component, int child) { throw new IllegalStateException("not modelled"); }
        public void sendItemZoomOnInterface(int item, int zoom, int component, int child) { throw new IllegalStateException("not modelled"); }
        public void sendPositionedGraphic(int id, int height, int delay, Location l) { throw new IllegalStateException("not modelled"); }
    }
    public final class SavedData {
        private final QuestData questData = new QuestData(Player.this);
        public QuestData getQuestData() { return questData; }
    }
    public final class AchievementDiaryManager {
        public boolean finishTask(Player player, DiaryType type, int level, int index) {
            W.emit("finishTask", player.index, type.name(), level, index);
            return true;
        }
    }
    public final class InterfaceManager {
        public void open(Component component) { W.emit("openInterface", index, component.getId()); }
    }
}
