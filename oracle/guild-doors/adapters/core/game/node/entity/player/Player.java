package core.game.node.entity.player;
import core.game.component.Component;
import core.game.container.impl.EquipmentContainer;
import core.game.dialogue.DialogueInterpreter;
import core.game.node.entity.Entity;
import core.game.node.entity.player.link.QuestRepository;
import core.game.node.entity.player.link.music.MusicPlayer;
import core.game.node.entity.skill.Skills;
import core.game.system.task.Pulse;
import core.game.world.map.Location;
import oracle.W;
/** Adapter: the one player of a case; every read is recorded and answered from the case. */
public final class Player extends Entity {
    private final Skills skills = new Skills();
    private final EquipmentContainer equipment = new EquipmentContainer();
    private final DialogueInterpreter interpreter = new DialogueInterpreter();
    private final PacketDispatch packets = new PacketDispatch();
    private final QuestRepository quests = new QuestRepository();
    private final MusicPlayer music = new MusicPlayer();
    private final PulseManager pulses = new PulseManager();
    private final InterfaceManager interfaces = new InterfaceManager();
    @Override public int getId() { return 0; }
    @Override public Location getLocation() { W.emit("location"); return W.location("player"); }
    public Skills getSkills() { return skills; }
    public EquipmentContainer getEquipment() { return equipment; }
    public DialogueInterpreter getDialogueInterpreter() { return interpreter; }
    public PacketDispatch getPacketDispatch() { return packets; }
    public QuestRepository getQuestRepository() { return quests; }
    public MusicPlayer getMusicPlayer() { return music; }
    public PulseManager getPulseManager() { return pulses; }
    public InterfaceManager getInterfaceManager() { return interfaces; }
    public int getArcheryTargets() { W.emit("archeryTargets"); return W.number("archeryTargets"); }
    public void setAttribute(String key, Object value) { W.emit("setAttribute", key, value instanceof core.game.node.Node ? ((core.game.node.Node) value).getId() : String.valueOf(value)); }
    public void sendMessage(String message) { W.emit("message", message); }
    public static final class PacketDispatch {
        public void sendMessage(String message) { W.emit("message", message); }
    }
    public static final class PulseManager {
        public void run(Pulse pulse) { W.emit("pulseRun", pulse.getClass().getSimpleName()); }
    }
    public static final class InterfaceManager {
        public void open(Component component) { W.emit("openInterface", component.getId()); }
    }
}
