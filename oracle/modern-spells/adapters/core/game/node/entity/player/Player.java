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
    /** Public as the original's field (SpellbookSwapDialogue reads player.skills). */
    public final Skills skills = new Skills(this);
    private final int id; private final Object at;
    /** The player of the case. */
    public Player() { this(0, null); }
    /** Another player (a bounty target): its id and tile. */
    public Player(int id, Object at) { this.id = id; this.at = at; }
    /** Another player of the case (W.other): its answers come from the case's "players" entry. */
    public Player(int id) { this(id, null); }
    @Override public int getId() { return id; }
    @Override public Location getLocation() { return Location.of(at != null ? at : W.stateOf(this).get("loc")); }
    public void sendMessage(String message) { W.emitAs(this, "message", message); }
    public String getUsername() { Object name = W.stateOf(this).get("username"); return name == null ? "player" + id : (String) name; }
    public boolean isActive() { W.emitAs(this, "active"); return W.flagOf(this, "active"); }
    public Settings getSettings() { return new Settings(this); }
    public IronmanManager getIronmanManager() { return new IronmanManager(this); }
    public static final class Settings {
        private final Player owner;
        Settings(Player owner) { this.owner = owner; }
        public boolean isAcceptAid() { W.emitAs(owner, "acceptAid"); return W.flagOf(owner, "acceptAid"); }
        public double getRunEnergy() { W.emitAs(owner, "runEnergy"); return ((Number) W.stateOf(owner).get("run")).doubleValue(); }
        @SuppressWarnings("unchecked")
        public void setRunEnergy(double value) { W.emitAs(owner, "setRunEnergy", W.bits(value)); W.stateOf(owner).put("run", value); }
        public int getSpecialEnergy() { W.emitAs(owner, "specialEnergy"); return W.numberOf(owner, "spec"); }
        @SuppressWarnings("unchecked")
        public void setSpecialEnergy(int value) { W.emitAs(owner, "setSpecialEnergy", value); W.stateOf(owner).put("spec", value); }
    }
    public static final class IronmanManager {
        private final Player owner;
        IronmanManager(Player owner) { this.owner = owner; }
        public boolean isIronman() { W.emitAs(owner, "ironman"); return W.flagOf(owner, "ironman"); }
    }
    public Skills getSkills() { return skills; }
    public Inventory getInventory() { return new Inventory(); }
    public Equipment getEquipment() { return new Equipment(); }
    @Override public ZoneMonitor getZoneMonitor() { return new ZoneMonitor(this); }
    public SavedData getSavedData() { return new SavedData(); }
    public Scripts getScripts() { return new Scripts(); }
    public PulseManager getPulseManager() { return new PulseManager(); }
    public WalkingQueue getWalkingQueue() { return new WalkingQueue(); }
    public DiaryManager getAchievementDiaryManager() { return new DiaryManager(); }
    public HouseManager getHouseManager() { return new HouseManager(); }
    public PacketDispatch getPacketDispatch() { return new PacketDispatch(this); }
    public Timers getTimers() { return new Timers(); }
    public InterfaceManager getInterfaceManager() { return new InterfaceManager(this); }
    public SpellBookState getSpellBookManager() { return new SpellBookState(); }
    public static final class SpellBookState {
        public int getSpellBook() { W.emit("spellBook"); Object book = W.state.get("book"); return book == null ? 192 : ((Number) book).intValue(); }
        /** setSpellBook(book): the book's interface id. */
        @SuppressWarnings("unchecked")
        public void setSpellBook(core.game.node.entity.player.link.SpellBookManager.SpellBook book) {
            W.emit("setSpellBook", book.getInterfaceId());
            W.state.put("book", book.getInterfaceId());
        }
        /** update(player): the tab and varbit 357 (recorded as one call). */
        public void update(Player player) { W.emit("updateSpellBook"); }
    }
    public DialogueInterpreter getDialogueInterpreter() { return new DialogueInterpreter(); }
    public boolean inCombat() { W.emit("inCombat"); return W.flag("inCombat"); }
    public static final class DialogueInterpreter {
        public boolean open(int id, Object... args) { W.emit("openDialogue", id); return true; }
        /** open(id, NPC): NPCContactInterface's contact (the NPC's id and location recorded). */
        public boolean open(int id, core.game.node.entity.npc.NPC npc) { W.emit("openDialogue", id, npc.getId(), npc.getLocation() == null ? null : npc.getLocation().json()); return true; }
        /** open(file, args): the file's class and the NPC's id. */
        public void open(core.game.dialogue.DialogueFile file, Object... args) {
            W.emit("openDialogueFile", file.getClass().getSimpleName(), args.length > 0 && args[0] instanceof core.game.node.entity.npc.NPC ? ((core.game.node.entity.npc.NPC) args[0]).getId() : null);
        }
        public void sendDialogue(String... messages) { W.emit("interpreterDialogue", String.join("|", messages)); }
    }
    public boolean isTeleBlocked() { W.emitAs(this, "teleBlocked"); return W.flagOf(this, "teleBlocked"); }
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
        private final Player owner;
        public ZoneMonitor(Player owner) { this.owner = owner; }
        /** isInZone(name): another player's answer comes from its "zones" entry. */
        @SuppressWarnings("unchecked")
        public boolean isInZone(String name) {
            W.emitAs(owner, "inZone", name);
            Object zones = W.stateOf(owner).get("zones");
            return zones instanceof JSONArray && ((JSONArray) zones).contains(name);
        }
        /** teleport(type, node): TeleotherSpells' zone check (node null). */
        public boolean teleport(int type, core.game.node.Node node) { W.emit("zoneTeleport", type); return !W.flag("zoneBlocked"); }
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
        private final Player owner;
        PacketDispatch(Player owner) { this.owner = owner; }
        public void sendMessage(String message) { W.emitAs(owner, "packetMessage", message); }
        public void sendGraphic(int id) { W.emit("sendGraphic", id); }
        public void sendAnimation(int id) { W.emit("sendAnimation", id); }
        public void sendItemZoomOnInterface(int item, int amount, int zoom, int iface, int child) { W.emit("itemZoom", item, amount, zoom, iface, child); }
        public void sendInterfaceConfig(int iface, int child, boolean hidden) { W.emit("interfaceConfig", iface, child, hidden); }
        public void sendString(String text, int iface, int child) { W.emitAs(owner, "sendString", text, iface, child); }
        public void sendPositionedGraphics(core.game.world.update.flag.context.Graphics g, Location at) { W.emit("positionedGraphics", g.getId(), g.getHeight(), g.getDelay(), at.json()); }
    }
    public static final class Timers {
        public Object getTimer(String name) { W.emit("getTimer", name); return W.listed("timers", name) ? name : null; }
    }
    public static final class InterfaceManager {
        private final Player owner;
        InterfaceManager(Player owner) { this.owner = owner; }
        public void setViewedTab(int tab) { W.emit("viewedTab", tab); }
        public void open(core.game.component.Component component) { W.emitAs(owner, "openInterface", component.getId()); }
        public void openSingleTab(core.game.component.Component component) { W.emit("openSingleTab", component.getId()); }
        public void openTab(core.game.component.Component component) { W.emit("openTab", component.getId()); }
        public void restoreTabs() { W.emit("restoreTabs"); }
        public boolean close() { W.emit("closeInterface"); return true; }
        public boolean isOpened() { W.emitAs(owner, "interfaceOpened"); return W.flagOf(owner, "interfaceOpened"); }
    }
}
