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
    @Override public int getId() { return 0; }
    @Override public Location getLocation() { return Location.of(W.state.get("loc")); }
    public void sendMessage(String message) { W.emit("message", message); }
    public Skills getSkills() { return skills; }
    public Inventory getInventory() { return new Inventory(); }
    public Equipment getEquipment() { return new Equipment(); }
    public ZoneMonitor getZoneMonitor() { return new ZoneMonitor(); }
    public SavedData getSavedData() { return new SavedData(); }
    public Scripts getScripts() { return new Scripts(); }
    public PulseManager getPulseManager() { return new PulseManager(); }
    public WalkingQueue getWalkingQueue() { return new WalkingQueue(); }
    public TeleportManager getTeleporter() { return new TeleportManager(); }
    public DiaryManager getAchievementDiaryManager() { return new DiaryManager(); }
    public HouseManager getHouseManager() { return new HouseManager(); }
    public PacketDispatch getPacketDispatch() { return new PacketDispatch(); }
    public Timers getTimers() { return new Timers(); }
    public Locks getLocks() { return new Locks(); }
    public Properties getProperties() { return new Properties(); }
    public InterfaceManager getInterfaceManager() { return new InterfaceManager(); }
    public SpellBookState getSpellBookManager() { return new SpellBookState(); }
    public static final class SpellBookState { public int getSpellBook() { W.emit("spellBook"); return 192; } }
    public boolean isTeleBlocked() { W.emit("teleBlocked"); return W.flag("teleBlocked"); }
    public void dispatch(Event event) { W.emit("dispatch", event.describe()); }

    public static final class Inventory {
        public int getAmount(int id) { W.emit("amount", id); return W.amountOf(id); }
        @SuppressWarnings("unchecked")
        public boolean remove(Item... items) {
            JSONArray all = new JSONArray();
            for (Item i : items) all.add(i.json());
            W.emit("remove", all);
            boolean removedAll = true;
            for (Item i : items) if (!W.take(i.getId(), i.getAmount())) removedAll = false;
            return removedAll;
        }
        public boolean add(Item item) { W.emit("add", item.getId(), item.getAmount()); return W.put(item.getId(), item.getAmount()); }
        public boolean hasSpaceFor(Item item) { W.emit("hasSpaceFor", item.getId(), item.getAmount()); return W.flag("space"); }
        public Item[] toArray() {
            W.emit("toArray");
            JSONArray inv = W.array("inv");
            Item[] out = new Item[inv.size()];
            for (int i = 0; i < out.length; i++) {
                JSONArray s = (JSONArray) inv.get(i);
                if (s != null) out[i] = new Item(((Number) s.get(0)).intValue(), ((Number) s.get(1)).intValue(), i);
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
        public void run(Pulse pulse) {
            if (pulse instanceof MovementPulse) {
                W.emit("movementPulse");
                W.movement = (MovementPulse) pulse;
            } else {
                W.emit("run", pulse.toString());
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
    }
    public static final class Timers {
        public Object getTimer(String name) { W.emit("getTimer", name); return W.listed("timers", name) ? name : null; }
    }
    public static final class Locks {
        public boolean isTeleportLocked() { W.emit("teleportLocked"); return W.flag("teleportLocked"); }
    }
    public static final class Properties {
        public Location getTeleportLocation() { return null; }
        public void setTeleportLocation(Location location) { W.emit("teleportLocation", location.json()); }
    }
    public static final class InterfaceManager {
        public void setViewedTab(int tab) { W.emit("viewedTab", tab); }
    }
}
