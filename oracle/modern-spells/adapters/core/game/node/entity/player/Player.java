package core.game.node.entity.player;
import core.game.event.*;
import core.game.interaction.MovementPulse;
import core.game.node.entity.Entity;
import core.game.node.entity.player.link.TeleportManager;
import core.game.node.entity.player.link.diary.DiaryType;
import core.game.node.entity.skill.Skills;
import core.game.node.item.Item;
import core.game.system.task.Pulse;
import core.game.world.map.Location;
import core.game.world.map.zone.ZoneRestriction;
import oracle.W;
import org.json.simple.JSONArray;
/** Adapter: the one player of a case; every member the sources reach is recorded and answered from the case. */
public final class Player extends Entity {
    private final Skills skills = new Skills();
    private final int id; private final Object at;
    /** The player of the case. */
    public Player() { this(0, null); }
    /** Another player (a bounty target): its id and tile. */
    public Player(int id, Object at) { this.id = id; this.at = at; }
    @Override public int getId() { return id; }
    @Override public Location getLocation() { return Location.of(at != null ? at : W.state.get("loc")); }
    public void sendMessage(String message) { W.emit("message", message); }
    public Skills getSkills() { return skills; }
    public Inventory getInventory() { return new Inventory(); }
    public Equipment getEquipment() { return new Equipment(); }
    public ZoneMonitor getZoneMonitor() { return new ZoneMonitor(); }
    public SavedData getSavedData() { return new SavedData(); }
    public Scripts getScripts() { return new Scripts(); }
    public PulseManager getPulseManager() { return new PulseManager(); }
    public WalkingQueue getWalkingQueue() { return new WalkingQueue(); }
    public DiaryManager getAchievementDiaryManager() { return new DiaryManager(); }
    public HouseManager getHouseManager() { return new HouseManager(); }
    public PacketDispatch getPacketDispatch() { return new PacketDispatch(); }
    public Timers getTimers() { return new Timers(); }
    public InterfaceManager getInterfaceManager() { return new InterfaceManager(); }
    public SpellBookState getSpellBookManager() { return new SpellBookState(); }
    public static final class SpellBookState {
        public int getSpellBook() { W.emit("spellBook"); Object book = W.state.get("book"); return book == null ? 192 : ((Number) book).intValue(); }
    }
    public DialogueInterpreter getDialogueInterpreter() { return new DialogueInterpreter(); }
    public boolean inCombat() { W.emit("inCombat"); return W.flag("inCombat"); }
    public static final class DialogueInterpreter {
        public boolean open(int id, Object... args) { W.emit("openDialogue", id); return true; }
        public void sendDialogue(String... messages) { W.emit("interpreterDialogue", String.join("|", messages)); }
    }
    public boolean isTeleBlocked() { W.emit("teleBlocked"); return W.flag("teleBlocked"); }
    public void dispatch(Event event) { W.emit("dispatch", event.describe()); }

    public static final class Inventory {
        public int getAmount(int id) { W.emit("amount", id); return W.amountOf(id); }
        public int getAmount(Item item) { W.emit("amount", item.getId()); return W.amountOf(item.getId()); }
        public boolean containsItem(Item item) { W.emit("containsItem", item.getId(), item.getAmount()); return W.amountOf(item.getId()) >= item.getAmount(); }
        @SuppressWarnings("unchecked")
        public boolean remove(Item... items) {
            JSONArray all = new JSONArray();
            for (Item i : items) all.add(i.json());
            W.emit("remove", all);
            boolean removedAll = true;
            for (Item i : items) if (!W.take(i.getId(), i.getAmount())) removedAll = false;
            return removedAll;
        }
        public boolean add(Item item) {
            if (item.getCharge() == 1000) W.emit("add", item.getId(), item.getAmount());
            else W.emit("add", item.getId(), item.getAmount(), item.getCharge());
            return W.put(item.getId(), item.getAmount());
        }
        public boolean hasSpaceFor(Item item) { W.emit("hasSpaceFor", item.getId(), item.getAmount()); return W.flag("space"); }
        public Item[] toArray() {
            W.emit("toArray");
            JSONArray inv = W.array("inv");
            Item[] out = new Item[inv.size()];
            for (int i = 0; i < out.length; i++) {
                JSONArray s = (JSONArray) inv.get(i);
                if (s != null) out[i] = Item.inSlot(((Number) s.get(0)).intValue(), ((Number) s.get(1)).intValue(), i);
            }
            return out;
        }
    }
    public static final class Equipment {
        public Item get(int slot) {
            W.emit("equipment", slot);
            Object id = W.object("equip").get(Integer.toString(slot));
            return id == null ? null : new Item(((Number) id).intValue());
        }
        public boolean contains(int id, int amount) { W.emit("equipmentContains", id, amount); return W.object("equip").containsValue((long) id); }
    }
    public static final class ZoneMonitor {
        public boolean isInZone(String name) { W.emit("inZone", name); return W.listed("zones", name); }
        public boolean isRestricted(ZoneRestriction restriction) { W.emit("restricted", restriction.name()); return W.flag("restricted"); }
    }
    public static final class SavedData {
        public ActivityData getActivityData() { return new ActivityData(); }
    }
    public static final class ActivityData {
        public boolean isBonesToPeaches() { W.emit("bonesToPeaches"); return W.flag("bonesToPeaches"); }
    }
    public static final class Scripts {
        public void removeWeakScripts() { W.emit("removeWeakScripts"); }
    }
    public static final class PulseManager {
        public void run(Pulse pulse, core.game.node.entity.impl.PulseType type) { W.emit("runTyped", type.name()); run(pulse); }
        public void run(Pulse pulse) {
            if (pulse instanceof MovementPulse) {
                W.emit("movementPulse");
                W.movement = (MovementPulse) pulse;
            } else {
                W.emit("run", pulse.toString());
                W.pulse = pulse;
            }
        }
        public void clear() { W.emit("clearPulses"); }
        /** A movement pulse when the case says the player is walking; otherwise null. */
        public Pulse getCurrent() { W.emit("currentPulse"); return W.flag("walking") ? MovementPulse.WALKING : null; }
    }
    public static final class WalkingQueue {
        public void reset() { W.emit("resetWalk"); }
    }
    public static final class DiaryManager {
        public void finishTask(Player player, DiaryType type, int level, int index) { W.emit("finishTask", type.name(), level, index); }
        public Diary getDiary(DiaryType type) { return new Diary(type); }
    }
    public static final class Diary {
        private final DiaryType type;
        Diary(DiaryType type) { this.type = type; }
        public int getLevel() { W.emit("diaryLevel", type.name()); return W.number("diaryLevel"); }
    }
    public static final class HouseManager {
        public HouseLocation getLocation() { return new HouseLocation(); }
        public void preEnter(Player player, boolean buildingMode) { W.emit("housePreEnter", buildingMode); }
        public Location getEnterLocation() { W.emit("houseEnterLocation"); return Location.of(W.state.get("houseEnter")); }
        public void postEnter(Player player, boolean buildingMode) { W.emit("housePostEnter", buildingMode); }
    }
    public static final class HouseLocation {
        public Location getExitLocation() { W.emit("houseExit"); return Location.of(W.state.get("houseExit")); }
    }
    public static final class PacketDispatch {
        public void sendMessage(String message) { W.emit("packetMessage", message); }
        public void sendGraphic(int id) { W.emit("sendGraphic", id); }
        public void sendAnimation(int id) { W.emit("sendAnimation", id); }
        public void sendItemZoomOnInterface(int item, int amount, int zoom, int iface, int child) { W.emit("itemZoom", item, amount, zoom, iface, child); }
        public void sendPositionedGraphics(core.game.world.update.flag.context.Graphics g, Location at) { W.emit("positionedGraphics", g.getId(), g.getHeight(), g.getDelay(), at.json()); }
    }
    public static final class Timers {
        public Object getTimer(String name) { W.emit("getTimer", name); return W.listed("timers", name) ? name : null; }
    }
    public static final class InterfaceManager {
        public void setViewedTab(int tab) { W.emit("viewedTab", tab); }
        public void open(core.game.component.Component component) { W.emit("openInterface", component.getId()); }
        public boolean close() { W.emit("closeInterface"); return true; }
    }
}
