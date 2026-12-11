package core.game.node.entity.player;
import core.game.dialogue.DialogueInterpreter;
import core.game.node.entity.Entity;
import core.game.node.entity.combat.ImpactHandler;
import core.game.node.entity.skill.Skills;
import core.game.node.item.Item;
import core.game.world.update.flag.context.Animation;
import oracle.W;
/** Adapter: the one player of a case. */
public final class Player extends Entity {
    private final Skills skills = new Skills();
    private final Inventory inventory = new Inventory();
    private final PacketDispatch packets = new PacketDispatch();
    private final ImpactHandler impact = new ImpactHandler();
    private final DialogueInterpreter interpreter = new DialogueInterpreter();
    @Override public int getId() { return 0; }
    @Override public boolean isActive() { W.emit("active", "player"); return W.flag("playerActive"); }
    @Override public void lock(int ticks) { W.emit("lock", ticks); }
    public boolean animate(Animation animation) { W.emit("animate", animation.getId(), animation.getPriority().name()); return true; }
    public Skills getSkills() { return skills; }
    public Inventory getInventory() { return inventory; }
    public PacketDispatch getPacketDispatch() { return packets; }
    public ImpactHandler getImpactHandler() { return impact; }
    public DialogueInterpreter getDialogueInterpreter() { return interpreter; }
    public static final class Inventory {
        public int freeSlots() { W.emit("freeSlots"); return W.number("freeSlots"); }
        public boolean containsItem(Item item) { W.emit("containsItem", item.getId(), item.getAmount()); return W.flag("stethoscope"); }
        public boolean add(Item item) { W.emit("add", item.getId(), item.getAmount()); return W.flag("addFits"); }
    }
    public static final class PacketDispatch {
        public void sendMessage(String message) { W.emit("message", message); }
    }
}
