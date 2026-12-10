package core.game.node.entity.player;
import core.game.node.entity.Entity;
import core.game.node.entity.player.link.diary.DiaryType;
import core.game.node.item.Item;
import core.game.world.update.flag.context.Animation;
import oracle.W;
/** Adapter: the one player of a case. */
public final class Player extends Entity {
    private final Inventory inventory = new Inventory();
    private final Equipment equipment = new Equipment();
    private final PacketDispatch packets = new PacketDispatch();
    private final AchievementDiaryManager diaries = new AchievementDiaryManager();
    @Override public int getId() { return 0; }
    public boolean animate(Animation animation) {
        W.emit("playerAnimate", animation.getId(), animation.getDelay(), animation.getPriority() == null ? null : animation.getPriority().name());
        return true;
    }
    public void lock(int ticks) { W.emit("lock", ticks); }
    public void dispatch(Object event) {
        core.game.event.ResourceProducedEvent e = (core.game.event.ResourceProducedEvent) event;
        W.emit("resourceProduced", e.itemId, e.amount, e.source == null ? null : (Object) e.source.getId(), e.original);
    }
    public Inventory getInventory() { return inventory; }
    public Equipment getEquipment() { return equipment; }
    public PacketDispatch getPacketDispatch() { return packets; }
    public AchievementDiaryManager getAchievementDiaryManager() { return diaries; }
    /** Adapter: the declared inventory, a map of amounts, and the declared free slots. */
    public static final class Inventory {
        /** At least the amount is held. */
        public boolean contains(int id, int amount) { W.emit("contains", id, amount); return W.amount(id) >= amount; }
        public boolean containsItem(Item item) { return contains(item.getId(), item.getAmount()); }
        /** A removal succeeds when at least the amount is held. */
        public boolean remove(Item item) {
            boolean removed = W.take(item.getId(), item.getAmount());
            W.emit("remove", item.getId(), item.getAmount(), removed);
            return removed;
        }
        /** An addition succeeds unless the case declares the inventory refuses it. */
        public boolean add(Item item) {
            boolean added = !W.flag("refuseAdd");
            if (added) W.give(item.getId(), item.getAmount());
            W.emit("add", item.getId(), item.getAmount(), added);
            return added;
        }
        public int getAmount(Item item) { W.emit("getAmount", item.getId()); return W.amount(item.getId()); }
        public boolean hasSpaceFor(Item item) { W.emit("hasSpaceFor", item.getId(), item.getAmount()); return !W.flag("noSpace"); }
        public int freeSlot() { W.emit("freeSlot"); return W.number("freeSlot"); }
    }
    /** Adapter: the hands slot holds the case's declared gloves (a name) or nothing. */
    public static final class Equipment {
        public Item get(int slot) {
            W.emit("equipmentGet", slot);
            Object worn = W.state.get("hands");
            return worn == null ? null : new Item(((Number) worn).intValue());
        }
    }
    public static final class PacketDispatch {
        public void sendMessage(String message) { W.emit("message", message); }
    }
    /** Adapter: hasCompletedTask answers the case's declared flag; finishTask is recorded. */
    public static final class AchievementDiaryManager {
        public boolean hasCompletedTask(DiaryType type, int level, int index) {
            W.emit("hasCompletedTask", type.ordinal(), level, index);
            return W.flag("diaryDone");
        }
        public void finishTask(Player player, DiaryType type, int level, int index) {
            W.emit("finishTask", player == W.player, type.ordinal(), type.name(), level, index);
        }
    }
}
