package core.game.node.entity.player;
import core.game.component.Component;
import core.game.dialogue.DialogueInterpreter;
import core.game.node.entity.Entity;
import core.game.node.entity.skill.Skills;
import core.game.node.item.Item;
import core.game.world.update.flag.context.Animation;
import oracle.W;
/** Adapter: the one player of a case. */
public final class Player extends Entity {
    private final Skills skills = new Skills();
    private final Inventory inventory = new Inventory();
    private final PacketDispatch packets = new PacketDispatch();
    private final InterfaceManager interfaces = new InterfaceManager();
    private final DialogueInterpreter interpreter = new DialogueInterpreter();
    private final core.game.node.entity.player.link.diary.AchievementDiaryManager diaries = new core.game.node.entity.player.link.diary.AchievementDiaryManager();
    public core.game.node.entity.player.link.diary.AchievementDiaryManager getAchievementDiaryManager() { return diaries; }
    /** Player.sendMessage: the packet dispatch's, recorded under its own name. */
    public void sendMessage(String message) { W.emit("playerMessage", message); }
    @Override public int getId() { return 0; }
    public boolean animate(Animation animation) {
        W.emit("playerAnimate", animation.getId(), animation.getDelay(), animation.getPriority() == null ? null : animation.getPriority().name());
        return true;
    }
    public Skills getSkills() { return skills; }
    public Inventory getInventory() { return inventory; }
    public PacketDispatch getPacketDispatch() { return packets; }
    public InterfaceManager getInterfaceManager() { return interfaces; }
    public DialogueInterpreter getDialogueInterpreter() { return interpreter; }
    /** Adapter: the declared inventory, a map of amounts. */
    public static final class Inventory {
        /** At least the amount is held. */
        public boolean contains(int id, int amount) { W.emit("contains", id, amount); return W.amount(id) >= amount; }
        /** The pinned body: contains(item.getId(), item.getAmount()). */
        public boolean containsItem(Item item) { return contains(item.getId(), item.getAmount()); }
        /** A removal succeeds when at least the amount is held. */
        public boolean remove(Item item) {
            boolean removed = W.take(item.getId(), item.getAmount());
            W.emit("remove", item.getId(), item.getAmount(), removed);
            return removed;
        }
        /** Container.remove(Item...): each item is removed whether or not an earlier one was; true when all were. */
        public boolean remove(Item... items) {
            boolean all = true;
            for (Item item : items) {
                boolean removed = W.take(item.getId(), item.getAmount());
                W.emit("removeEach", item.getId(), item.getAmount(), removed);
                if (!removed) all = false;
            }
            return all;
        }
        /** An addition always succeeds. */
        public boolean add(Item item) { W.give(item.getId(), item.getAmount()); W.emit("add", item.getId(), item.getAmount()); return true; }
        /** Container.getAmount: 0 for a null item. */
        public int getAmount(Item item) {
            if (item == null) { W.emit("getAmount", (Object) null); return 0; }
            W.emit("getAmount", item.getId());
            return W.amount(item.getId());
        }
    }
    public static final class PacketDispatch {
        public void sendMessage(String message) { W.emit("message", message); }
    }
    public static final class InterfaceManager {
        public Component open(Component component) { W.emit("open", component.getId()); return component; }
        public boolean close() { W.emit("close"); return true; }
    }
}
