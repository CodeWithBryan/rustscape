package core.game.node.entity.player;
import core.game.node.entity.Entity;
import core.game.node.item.Item;
import core.game.world.map.Location;
import oracle.W;
/** Adapter: the one player of a case. */
public final class Player extends Entity {
    private final Inventory inventory = new Inventory();
    private final Equipment equipment = new Equipment();
    private final PacketDispatch packets = new PacketDispatch();
    public Player() { super(null, null); }
    @Override public String getName() { return (String) W.state.get("name"); }
    /** The case's name (FalconryPlugin compares it with the falcon's owner). */
    public String getUsername() { return (String) W.state.get("name"); }
    @Override public Location getLocation() { return W.playerLocation(); }
    public void sendMessage(String message) { W.emit("message", message); }
    private final core.game.node.entity.player.link.SpellBookManager spellBook = new core.game.node.entity.player.link.SpellBookManager();
    public core.game.node.entity.player.link.SpellBookManager getSpellBookManager() { return spellBook; }
    public Inventory getInventory() { return inventory; }
    public Equipment getEquipment() { return equipment; }
    public PacketDispatch getPacketDispatch() { return packets; }
    public static final class Inventory {
        public boolean containsItem(Item item) { W.emit("contains", item.getId(), item.getAmount()); return W.held(item.getId()) >= item.getAmount(); }
        public boolean contains(int id, int amount) { W.emit("contains", id, amount); return W.held(id) >= amount; }
        public int getAmount(Item item) { W.emit("amount", item.getId()); return W.held(item.getId()); }
        public int freeSlots() { W.emit("freeSlots"); return W.number("free"); }
        public boolean remove(Item item) { return W.remove(item); }
        /** get(slot): the case's "invSlots" (ImpBoxListener's interface reads the clicked slot). */
        public Item get(int slot) { return W.invSlot(slot); }
        /** toArray(): not used by the cases (LightSource.getActiveLightSource is not called). */
        public Item[] toArray() { throw new UnsupportedOperationException("inventory toArray"); }
        public boolean remove(Item... items) {
            boolean all = true;
            for (Item item : items) all &= W.remove(item);
            return all;
        }
        /** add(item, player): the original drops what does not fit; the declared inventory always takes it. */
        public boolean add(Item item, Player player) { W.emit("addOrDrop", item.getId(), item.getAmount()); W.add(item); return true; }
        /** add(item): a case's "full" inventory refuses it (HunterTracking's rewards). */
        public boolean add(Item item) {
            if (W.flag("full")) { W.emit("addRefused", item.getId(), item.getAmount()); return false; }
            W.add(item);
            return true;
        }
        public boolean add(Item... items) {
            for (Item item : items) W.add(item);
            return true;
        }
    }
    private final core.game.node.entity.player.link.diary.AchievementDiaryManager diaries = new core.game.node.entity.player.link.diary.AchievementDiaryManager();
    public core.game.node.entity.player.link.diary.AchievementDiaryManager getAchievementDiaryManager() { return diaries; }
    private final InterfaceManager interfaces = new InterfaceManager();
    public InterfaceManager getInterfaceManager() { return interfaces; }
    /** The player's interfaces: close, the overlay (the case's "overlay" answers getOverlay until one is opened or closed). */
    public static final class InterfaceManager {
        private Boolean overlay;
        public void close() { W.emit("closeInterface"); }
        public void closeOverlay() { W.emit("closeOverlay"); overlay = false; }
        public core.game.component.Component getOverlay() {
            W.emit("getOverlay");
            boolean open = overlay != null ? overlay : W.flag("overlay");
            return open ? new core.game.component.Component(-1) : null;
        }
        public void openOverlay(core.game.component.Component component) { W.emit("openOverlay", component.getId()); overlay = true; }
    }
    /** The case's "teleblocked", "combat", "ironman" (an IronmanMode name) and "wildy" (the skull level). */
    public boolean isTeleBlocked() { W.emit("teleBlocked"); return W.flag("teleblocked"); }
    public boolean inCombat() { W.emit("inCombat"); return W.flag("combat"); }
    public IronmanManager getIronmanManager() { return new IronmanManager(); }
    public static final class IronmanManager {
        public core.game.node.entity.player.link.IronmanMode getMode() {
            W.emit("ironmanMode");
            Object m = W.state.get("ironman");
            return core.game.node.entity.player.link.IronmanMode.valueOf(m == null ? "NONE" : (String) m);
        }
    }
    public SkullManager getSkullManager() { return new SkullManager(); }
    public static final class SkullManager {
        public int getLevel() { W.emit("skullLevel"); Object v = W.state.get("wildy"); return v == null ? 0 : ((Number) v).intValue(); }
    }
    public ZoneMonitor getZoneMonitor() { return new ZoneMonitor(); }
    private final DialogueInterpreter dialogues = new DialogueInterpreter();
    public DialogueInterpreter getDialogueInterpreter() { return dialogues; }
    public static final class DialogueInterpreter {
        public void sendDialogue(String... messages) { W.emit("dialogue", String.join("|", messages)); }
        /** open(id, args...): recorded with the arguments' kinds (FalconryPlugin's "quick-falconry"). */
        @SuppressWarnings("unchecked")
        public boolean open(int id, Object... args) {
            org.json.simple.JSONArray a = new org.json.simple.JSONArray();
            for (Object o : args) a.add(W.json(o));
            W.emit("openDialogue", id, a);
            return true;
        }
    }
    public static final class Equipment {
        public boolean containsItem(Item item) { W.emit("equipped", item.getId()); return W.equipped(item.getId()); }
        public boolean contains(int id, int amount) { W.emit("equipped", id); return W.equipped(id); }
        /** The declared weapon (the state's "weapon", or none); the other slots are the case's "slots" (slot -> id), when given. */
        public Item get(int slot) {
            W.emit("equipmentSlot", slot);
            Object id = slot == 3 ? W.state.get("weapon") : W.slot(slot);
            return id == null ? null : new Item(((Number) id).intValue());
        }
        /** remove(item): the id taken from the declared equipment (and the weapon slot when it is the weapon). */
        public boolean remove(Item item) { return W.unequip(item.getId()); }
        /** toArray(): not used by the cases (LightSource.getActiveLightSource is not called). */
        public Item[] toArray() { throw new UnsupportedOperationException("equipment toArray"); }
        /** add(item, fire, fromInventory): recorded; the case's "equipRefused" refuses it, otherwise it is worn (a weapon-slot id of "weaponItems" becomes the weapon). */
        public boolean add(Item item, boolean fire, boolean fromInventory) { return W.equip(item.getId(), fire, fromInventory); }
    }
    public static final class ZoneMonitor {
        public boolean isInZone(String name) { W.emit("inZone", name); return name.equals(W.state.get("zone")); }
    }
    public static final class PacketDispatch {
        public void sendMessage(String message) { W.emit("message", message); }
        public void sendIfaceSettings(int settings, int child, int iface, int from, int to) { W.emit("ifaceSettings", settings, child, iface, from, to); }
        public void sendPositionedGraphic(int id, int height, int delay, Location location) { W.emit("positionedGraphic", id, height, delay, W.loc(location)); }
    }
}
