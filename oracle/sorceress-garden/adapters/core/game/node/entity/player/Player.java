package core.game.node.entity.player;
import core.game.component.Component;
import core.game.container.Container;
import core.game.container.impl.EquipmentContainer;
import core.game.dialogue.DialogueInterpreter;
import core.game.node.entity.Entity;
import core.game.node.entity.player.link.quest.QuestRepository;
import core.game.node.entity.skill.Skills;
import core.game.world.map.Location;
import java.util.HashMap;
import kotlin.Unit;
import kotlin.jvm.functions.Function1;
import oracle.W;
/** Adapter: one case player (its index); every read and call is recorded and answered from the declared state. */
public final class Player extends Entity {
    public final int index;
    private final Skills skills;
    private final Container inventory;
    private final EquipmentContainer equipment;
    private final InterfaceManager interfaceManager = new InterfaceManager();
    private final PacketDispatch packetDispatch = new PacketDispatch();
    private final Properties properties = new Properties();
    private final DialogueInterpreter dialogueInterpreter;
    private final QuestRepository questRepository;
    private final Locks locks = new Locks();
    private final SavedData savedData = new SavedData();
    /** The logout listeners by key, their puts and removes recorded. */
    public final HashMap<String, Function1<Player, Unit>> logoutListeners = new HashMap<String, Function1<Player, Unit>>() {
        @Override public Function1<Player, Unit> put(String key, Function1<Player, Unit> value) {
            W.emit("logoutListener", index, key);
            return super.put(key, value);
        }
        @Override public Function1<Player, Unit> remove(Object key) {
            W.emit("removeLogoutListener", index, key);
            return super.remove(key);
        }
    };
    public Player(int index) {
        this.index = index;
        skills = new Skills(this);
        inventory = new Container(this);
        equipment = new EquipmentContainer(this);
        dialogueInterpreter = new DialogueInterpreter(this);
        questRepository = new QuestRepository(this);
    }
    @Override public Object who() { return index; }
    @Override public int getId() { return 0; }
    public Skills getSkills() { return skills; }
    public Container getInventory() { return inventory; }
    public EquipmentContainer getEquipment() { return equipment; }
    public InterfaceManager getInterfaceManager() { return interfaceManager; }
    public PacketDispatch getPacketDispatch() { return packetDispatch; }
    public Properties getProperties() { return properties; }
    public DialogueInterpreter getDialogueInterpreter() { return dialogueInterpreter; }
    public QuestRepository getQuestRepository() { return questRepository; }
    public Locks getLocks() { return locks; }
    public SavedData getSavedData() { return savedData; }
    @Override public Location getLocation() {
        W.emit("location", index);
        return W.location(W.player(index).get("location"));
    }
    @SuppressWarnings("unchecked")
    public void setLocation(Location location) {
        W.emit("setLocation", index, W.loc(location));
        W.player(index).put("location", W.loc(location));
    }
    @Override public boolean isActive() {
        W.emit("active", index);
        return !Boolean.FALSE.equals(W.player(index).get("active"));
    }
    public void lock() { W.emit("lock", index); }
    public void unlock() { W.emit("unlock", index); }
    public void sendMessage(String message) { W.emit("sendMessage", index, message); }

    public final class InterfaceManager {
        public void openOverlay(Component component) { W.emit("openOverlay", index, component.getId()); }
        public void closeOverlay() { W.emit("closeOverlay", index); }
        public boolean close() { W.emit("closeInterfaces", index); return true; }
    }
    public final class PacketDispatch {
        public void sendMessage(String message) { W.emit("dispatchMessage", index, message); }
    }
    public final class Properties {
        public Location getTeleportLocation() { return null; }
        public void setTeleportLocation(Location location) { W.emit("teleport", index, W.loc(location)); }
    }
    public final class Locks {
        public boolean isInteractionLocked() {
            W.emit("interactionLocked", index);
            return Boolean.TRUE.equals(W.player(index).get("locked"));
        }
    }
    public final class SavedData {
        private final GlobalData global = new GlobalData();
        public GlobalData getGlobalData() { return global; }
    }
    public final class GlobalData {
        public boolean hasSpokenToApprentice() {
            W.emit("spokenToApprentice", index);
            return Boolean.TRUE.equals(W.player(index).get("apprentice"));
        }
        @SuppressWarnings("unchecked")
        public void setApprentice(boolean value) {
            W.emit("setApprentice", index, value);
            W.player(index).put("apprentice", value);
        }
    }
}
