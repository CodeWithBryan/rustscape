package core.game.node.entity.player;
import core.game.component.Component;
import core.game.container.Container;
import core.game.container.impl.EquipmentContainer;
import core.game.dialogue.DialogueInterpreter;
import core.game.node.entity.Entity;
import core.game.node.entity.player.link.diary.AchievementDiaryManager;
import core.game.node.entity.player.link.quest.QuestRepository;
import core.game.system.task.Pulse;
import core.game.world.map.Location;
import oracle.W;
/** Adapter: the one player of a case; every read is recorded and answered from the case. */
public final class Player extends Entity {
    private final EquipmentContainer equipment = new EquipmentContainer();
    private final Container inventory = new Container("inventory");
    private final DialogueInterpreter interpreter = new DialogueInterpreter();
    private final PacketDispatch packets = new PacketDispatch();
    private final PulseManager pulses = new PulseManager();
    private final InterfaceManager interfaces = new InterfaceManager();
    private final AchievementDiaryManager diary = new AchievementDiaryManager();
    private final Properties properties = new Properties();
    private final QuestRepository quests = new QuestRepository();
    private final SavedData saved = new SavedData();
    @Override public int getId() { return 0; }
    @Override public Location getLocation() { W.emit("location"); return Location.create(W.number("x"), W.number("y"), W.number("z")); }
    public EquipmentContainer getEquipment() { return equipment; }
    public Container getInventory() { return inventory; }
    public DialogueInterpreter getDialogueInterpreter() { return interpreter; }
    public PacketDispatch getPacketDispatch() { return packets; }
    public PulseManager getPulseManager() { return pulses; }
    public InterfaceManager getInterfaceManager() { return interfaces; }
    public AchievementDiaryManager getAchievementDiaryManager() { return diary; }
    public Properties getProperties() { return properties; }
    public QuestRepository getQuestRepository() { return quests; }
    public SavedData getSavedData() { return saved; }
    public void lock(int ticks) { W.emit("lock", ticks); }
    public void unlock() { W.emit("unlock"); }
    public static final class PacketDispatch {
        public void sendMessage(String message) { W.emit("dispatchMessage", message); }
    }
    public static final class PulseManager {
        /** The pulse's class and, for a ShipTravelPulse, its ship (the private field, read by reflection). */
        public void run(Pulse pulse) {
            Object ship = null;
            try {
                java.lang.reflect.Field f = pulse.getClass().getDeclaredField("ship");
                f.setAccessible(true);
                ship = ((Enum<?>) f.get(pulse)).name();
            } catch (ReflectiveOperationException e) {
                ship = null;
            }
            W.emit("pulseRun", pulse.getClass().getSimpleName(), ship);
            W.pulse = pulse;
        }
    }
    public static final class InterfaceManager {
        public void open(Component component) { W.emit("openInterface", component.getId()); }
        public void openOverlay(Component component) { W.emit("openOverlay", component.getId()); }
        public boolean close() { W.emit("closeInterface"); return true; }
    }
    public static final class Properties {
        public void setTeleportLocation(Location location) {
            W.emit("teleport", location.getX(), location.getY(), location.getZ());
        }
    }
    public static final class SavedData {
        private final QuestData quest = new QuestData();
        public QuestData getQuestData() { return quest; }
    }
    public static final class QuestData {
        public boolean getDragonSlayerAttribute(String name) {
            W.emit("dragonSlayerAttribute", name);
            return W.flag("dsShip");
        }
    }
}
