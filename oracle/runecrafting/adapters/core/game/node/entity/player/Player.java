package core.game.node.entity.player;
import content.data.Quests;
import core.game.component.Component;
import core.game.event.Event;
import core.game.event.TeleportEvent;
import core.game.node.entity.Entity;
import core.game.node.entity.player.info.Rights;
import core.game.node.item.Item;
import core.game.system.task.Pulse;
import core.game.world.map.Location;
import oracle.W;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;
/** Adapter: the one player of a case; answers come from the declared state. */
public final class Player extends Entity {
    private final Inventory inventory = new Inventory();
    @Override protected String label() { return "player"; }
    @Override public int getId() { return 0; }
    @Override public Location getLocation() {
        W.emit("location");
        JSONArray at = W.list("location");
        return new Location(((Number) at.get(0)).intValue(), ((Number) at.get(1)).intValue(), ((Number) at.get(2)).intValue());
    }
    public void sendMessage(String message) { W.emit("message", message); }
    /** The inventory, bank or equipment holds the item: the case's "has" ids. */
    public boolean hasItem(Item item) { W.emit("hasItem", item.getId()); return W.list("has").contains((long) item.getId()); }
    public QuestRepository getQuestRepository() { return new QuestRepository(); }
    public Details getDetails() { return new Details(); }
    public PacketDispatch getPacketDispatch() { return new PacketDispatch(); }
    public InterfaceManager getInterfaceManager() { return new InterfaceManager(); }
    public PulseManager getPulseManager() { return new PulseManager(); }
    public Inventory getInventory() { return inventory; }
    public SavedData getSavedData() { return new SavedData(); }
    public AchievementDiaryManager getAchievementDiaryManager() { return new AchievementDiaryManager(); }
    public Equipment getEquipment() { return new Equipment(); }
    /** The unmodified PouchManager; the driver makes a new one for each case. */
    public content.global.skill.runecrafting.PouchManager pouchManager;
    public content.global.skill.runecrafting.PouchManager getPouchManager() { return pouchManager; }
    public core.game.node.entity.skill.Skills getSkills() { return new core.game.node.entity.skill.Skills(); }
    public DialogueInterpreter getDialogueInterpreter() { return new DialogueInterpreter(); }
    public void incrementAttribute(String key, int amount) { W.emit("incrementAttribute", key, amount); }
    @SuppressWarnings("unchecked")
    public <T> T getAttribute(String key, T fallback) {
        W.emit("getAttribute", key);
        Object value = W.map("attr").get(key);
        if (value == null) return fallback;
        return (T) (value instanceof Number ? (Object) ((Number) value).intValue() : value);
    }
    public void dispatch(Event event) {
        TeleportEvent e = (TeleportEvent) event;
        W.emit("dispatch", "TeleportEvent", e.getType().name(), e.getMethod().name(), ((core.game.node.entity.npc.NPC) e.getSource()).id(), e.getLocation().json());
    }

    public static final class AchievementDiaryManager {
        public void finishTask(Player player, core.game.node.entity.player.link.diary.DiaryType type, int level, int task) {
            W.emit("finishTask", type.name(), level, task);
        }
        public Diary getDiary(core.game.node.entity.player.link.diary.DiaryType type) { return new Diary(type); }
    }
    public static final class Diary {
        private final core.game.node.entity.player.link.diary.DiaryType type;
        Diary(core.game.node.entity.player.link.diary.DiaryType type) { this.type = type; }
        public boolean isComplete(int level) {
            W.emit("diaryComplete", type.name(), level);
            return W.flag("diary");
        }
    }
    /** The worn items: the declared map of slot name to item id; the amulet's charge is declared apart. */
    public static final class Equipment {
        public boolean containsItem(Item item) {
            W.emit("equipmentContains", item.getId());
            return W.map("equipment").values().contains((long) item.getId());
        }
        public Item get(int slot) {
            W.emit("equipmentGet", slot);
            Object id = W.map("equipment").get(slot == 2 ? "NECK" : Integer.toString(slot));
            if (id == null) return null;
            return new Item(((Number) id).intValue(), 1, W.number("amuletCharge")) {
                @Override @SuppressWarnings("unchecked")
                public void setCharge(int charge) { super.setCharge(charge); W.state.put("amuletCharge", charge); }
            };
        }
        public boolean remove(Item item, boolean fire) {
            W.emit("equipmentRemove", item.getId(), fire);
            return W.map("equipment").values().remove((long) item.getId());
        }
    }
    public static final class DialogueInterpreter {
        public boolean open(int id, Object... args) {
            if (args[0] instanceof Item) W.emit("openDialogue", id, ((Item) args[0]).getId());
            else W.emit("openDialogue", id, "npc", args.length);
            return true;
        }
    }
    public static final class QuestRepository {
        public boolean isComplete(Quests quest) { W.emit("repositoryComplete", quest.getQuestName()); return W.flag("questComplete"); }
    }
    public static final class Details {
        public Rights getRights() { W.emit("rights"); return W.flag("admin") ? Rights.ADMINISTRATOR : Rights.REGULAR_PLAYER; }
    }
    public static final class PacketDispatch {
        public void sendMessage(String message) { W.emit("message", message); }
    }
    public static final class InterfaceManager {
        public void openOverlay(Component component) { W.emit("openOverlay", component.getId()); }
        public boolean close() { W.emit("closeInterfaces"); return true; }
        public void closeOverlay() { W.emit("closeOverlay"); }
    }
    /** PulseManager.run: recorded and kept; the pulse is started as the manager does. */
    public static final class PulseManager {
        public void run(Pulse pulse) {
            W.emit("run", pulse.getClass().getName());
            W.pulses.add(pulse);
            pulse.start();
        }
    }
    /** The declared inventory: a list of slots, each null or [id, amount, charge]. */
    public static final class Inventory {
        private JSONArray slots() { return W.list("inventory"); }
        private int amountOf(int id) {
            int n = 0;
            for (Object o : slots()) {
                if (o == null) continue;
                JSONArray s = (JSONArray) o;
                if (((Number) s.get(0)).intValue() == id) n += ((Number) s.get(1)).intValue();
            }
            return n;
        }
        public boolean contains(int id, int amount) { W.emit("contains", id, amount); return amountOf(id) >= amount; }
        public int getAmount(Item item) { W.emit("amount", item.getId()); return amountOf(item.getId()); }
        public int getAmount(int id) { W.emit("amount", id); return amountOf(id); }
        public int getSlot(Item item) {
            W.emit("getSlot", item.getId());
            JSONArray slots = slots();
            for (int i = 0; i < slots.size(); i++) {
                Object o = slots.get(i);
                if (o != null && ((Number) ((JSONArray) o).get(0)).intValue() == item.getId()) return i;
            }
            return -1;
        }
        /** Container.get(slot): null outside the slots or for an empty one; its charge is the slot's. */
        public Item get(int slot) {
            W.emit("get", slot);
            JSONArray slots = slots();
            if (slot < 0 || slot >= slots.size() || slots.get(slot) == null) return null;
            JSONArray s = (JSONArray) slots.get(slot);
            return new Item(((Number) s.get(0)).intValue(), ((Number) s.get(1)).intValue(), ((Number) s.get(2)).intValue()) {
                @Override public int getCharge() { super.getCharge(); return ((Number) s.get(2)).intValue(); }
                @Override @SuppressWarnings("unchecked")
                public void setCharge(int charge) { super.setCharge(charge); s.set(2, charge); }
            };
        }
        @SuppressWarnings("unchecked")
        public boolean remove(Item item) {
            W.emit("remove", item.getId(), item.getAmount());
            if (amountOf(item.getId()) < item.getAmount()) return false;
            int left = item.getAmount();
            JSONArray slots = slots();
            for (int i = 0; i < slots.size() && left > 0; i++) {
                Object o = slots.get(i);
                if (o == null) continue;
                JSONArray s = (JSONArray) o;
                if (((Number) s.get(0)).intValue() != item.getId()) continue;
                int have = ((Number) s.get(1)).intValue();
                int take = Math.min(have, left);
                left -= take;
                if (have == take) slots.set(i, null); else s.set(1, have - take);
            }
            return true;
        }
        @SuppressWarnings("unchecked")
        public boolean add(Item item) {
            W.emit("add", item.getId(), item.getAmount());
            JSONArray slots = slots();
            for (int i = 0; i < slots.size(); i++) {
                if (slots.get(i) == null) {
                    JSONArray s = new JSONArray();
                    s.add(item.getId()); s.add(item.getAmount()); s.add(1000);
                    slots.set(i, s);
                    return true;
                }
            }
            return false;
        }
    }
    public static final class SavedData {
        public GlobalData getGlobalData() { return new GlobalData(); }
    }
    public static final class GlobalData {
        public void resetAbyss() { W.emit("resetAbyss"); W.list("abyss").clear(); }
        public boolean hasAbyssCharge(int index) { W.emit("hasAbyssCharge", index); return W.list("abyss").contains((long) index); }
        @SuppressWarnings("unchecked")
        public void setAbyssCharge(int index) { W.emit("setAbyssCharge", index); W.list("abyss").add((long) index); }
        public int getEssenceTeleporter() { W.emit("essenceTeleporter"); return W.number("teleporter"); }
        @SuppressWarnings("unchecked")
        public void setEssenceTeleporter(int id) { W.emit("setEssenceTeleporter", id); W.state.put("teleporter", id); }
    }
}
