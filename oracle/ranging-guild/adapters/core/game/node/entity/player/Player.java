package core.game.node.entity.player;
import core.game.component.Component;
import core.game.container.Container;
import core.game.container.impl.EquipmentContainer;
import core.game.dialogue.DialogueInterpreter;
import core.game.node.entity.Entity;
import core.game.node.entity.player.link.diary.DiaryType;
import core.game.node.entity.skill.Skills;
import core.game.system.task.Pulse;
import core.game.world.map.Location;
import core.game.world.update.flag.context.Animation;
import oracle.W;
/** Adapter: the one player of a case; every read is recorded and answered from the case. */
public final class Player extends Entity {
    private final Skills skills = new Skills();
    private final EquipmentContainer equipment = new EquipmentContainer();
    private final Container inventory = new Container("inventory");
    private final Container bank = new Container("bank");
    private final DialogueInterpreter interpreter = new DialogueInterpreter();
    private final PacketDispatch packets = new PacketDispatch();
    private final PulseManager pulses = new PulseManager();
    private final InterfaceManager interfaces = new InterfaceManager();
    private final DiaryManager diary = new DiaryManager();
    private final Properties properties = new Properties();
    private final Prayer prayer = new Prayer();
    @Override public int getId() { return 0; }
    @Override public Location getLocation() { W.emit("location"); return Location.create(W.number("x"), W.number("y"), W.number("z")); }
    public Skills getSkills() { return skills; }
    public EquipmentContainer getEquipment() { return equipment; }
    public Container getInventory() { return inventory; }
    public Container getBank() { return bank; }
    public DialogueInterpreter getDialogueInterpreter() { return interpreter; }
    public PacketDispatch getPacketDispatch() { return packets; }
    public PulseManager getPulseManager() { return pulses; }
    public InterfaceManager getInterfaceManager() { return interfaces; }
    public DiaryManager getAchievementDiaryManager() { return diary; }
    public Properties getProperties() { return properties; }
    public Prayer getPrayer() { return prayer; }
    public int getArcheryTargets() { W.emit("archeryTargets"); return W.number("archeryTargets"); }
    public void setArcheryTargets(int value) { W.emit("setArcheryTargets", value); W.put("archeryTargets", (long) value); }
    public int getArcheryTotal() { W.emit("archeryTotal"); return W.number("archeryTotal"); }
    public void setArcheryTotal(int value) { W.emit("setArcheryTotal", value); W.put("archeryTotal", (long) value); }
    public void setAttribute(String key, Object value) { W.emit("setAttribute", key, value instanceof core.game.node.Node ? ((core.game.node.Node) value).getId() : String.valueOf(value)); }
    public void sendMessage(String message) { W.emit("message", message); }
    public void animate(Animation animation) { W.emit("animate", animation == null ? null : animation.getId()); }
    public void lock(int ticks) { W.emit("lock", ticks); }
    public void debug(String message) { W.emit("debug", message); }
    public static final class PacketDispatch {
        public void sendMessage(String message) { W.emit("dispatchMessage", message); }
        public void sendString(String text, int iface, int child) { W.emit("sendString", text, iface, child); }
    }
    public static final class PulseManager {
        public void run(Pulse pulse) { W.emit("pulseRun", pulse.getClass().getSimpleName()); W.pulse = pulse; }
    }
    public static final class InterfaceManager {
        public void open(Component component) { W.emit("openInterface", component.getId()); }
        public void openComponent(int id) { W.emit("openComponent", id); }
        public boolean close() { W.emit("closeInterface"); return true; }
    }
    public static final class DiaryManager {
        public boolean hasCompletedTask(DiaryType type, int level, int task) {
            W.emit("diaryCompleted", type.name(), level, task);
            return W.flag("diaryDone");
        }
        public void finishTask(Player player, DiaryType type, int level, int task) {
            W.emit("diaryFinish", type.name(), level, task);
            W.put("diaryDone", true);
        }
    }
    public static final class Properties {
        public int getAttackSpeed() { W.emit("attackSpeed"); return W.number("attackSpeed"); }
        public int[] getBonuses() {
            W.emit("bonuses");
            int[] bonuses = new int[15];
            bonuses[14] = W.number("rangeStrength");
            return bonuses;
        }
    }
    public static final class Prayer {
        public double getSkillBonus(int skill) {
            W.emit("prayerBonus", skill);
            Object b = W.state.get("prayerBonus");
            return b == null ? 0.0 : ((Number) b).doubleValue();
        }
    }
}
