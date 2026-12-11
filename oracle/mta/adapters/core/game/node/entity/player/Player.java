package core.game.node.entity.player;
import core.game.component.Component;
import core.game.container.Container;
import core.game.dialogue.DialogueAction;
import core.game.node.Node;
import core.game.node.entity.Entity;
import core.game.node.entity.combat.ImpactHandler;
import core.game.node.entity.skill.Skills;
import core.game.node.item.Item;
import core.game.world.map.Location;
import core.game.world.update.flag.context.Animation;
import core.game.world.update.flag.context.Graphics;
import oracle.W;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;
/** Adapter: a named player of the case; its saved data, levels and containers are declared, its calls recorded. */
public class Player extends Entity {
    public final String pname;
    public final java.util.Map<String, Object> objects = new java.util.HashMap<>();
    public final java.util.List<DialogueAction> actions = new java.util.ArrayList<>();
    private final Container inventory, equipment, bank;
    public Player(String name) {
        super(-1, null); pname = name;
        inventory = new Container(name, "inventory"); equipment = new Container(name, "equipment"); bank = new Container(name, "bank");
    }
    private JSONObject d() { return W.player(pname); }
    @Override public String getName() { return pname; }
    @Override public Location getLocation() { JSONArray l = (JSONArray) d().get("location"); return new Location(((Number) l.get(0)).intValue(), ((Number) l.get(1)).intValue(), ((Number) l.get(2)).intValue()); }
    @Override public boolean isActive() { W.emit("isActive", pname); return !W.flag(d(), "inactive"); }
    @Override public void teleport(Location l) { W.emit("teleport", pname, l.getX(), l.getY(), l.getZ()); }
    @Override public void setLocation(Location l) { W.emit("setLocation", pname, l.getX(), l.getY(), l.getZ()); }
    public void sendMessage(String m) { W.emit("message", pname, m); }
    public void lock(int ticks) { W.emit("lock", pname, ticks); }
    public void lock() { lock(Integer.MAX_VALUE); }
    public void unlock() { W.emit("unlock", pname); }
    public void animate(Animation a) { W.emit("animate", pname, a.id); }
    public boolean hasItem(Item item) { W.emit("hasItem", pname, item.getId()); return inventory.containItems(item.getId()) || bank.containItems(item.getId()) || equipment.containItems(item.getId()); }
    public Container getInventory() { return inventory; }
    public Container getEquipment() { return equipment; }
    public Container getBank() { return bank; }
    public Skills getSkills() { return new Skills(pname); }
    public ImpactHandler getImpactHandler() { return new ImpactHandler(pname); }

    public final class ActivityData {
        private JSONArray pz() { return (JSONArray) d().get("pizazz"); }
        public boolean isStartedMta() { W.emit("isStartedMta", pname); return W.flag(d(), "startedMta"); }
        public int getPizazzPoints(int i) { W.emit("getPizazzPoints", pname, i); return ((Number) pz().get(i)).intValue(); }
        @SuppressWarnings("unchecked") public void incrementPizazz(int i, int a) { W.emit("incrementPizazz", pname, i, a); pz().set(i, (long) (((Number) pz().get(i)).intValue() + a)); }
        @SuppressWarnings("unchecked") public void decrementPizazz(int i, int a) { W.emit("decrementPizazz", pname, i, a); pz().set(i, (long) (((Number) pz().get(i)).intValue() - a)); }
        public boolean isBonesToPeaches() { W.emit("isBonesToPeaches", pname); return W.flag(d(), "bonesToPeaches"); }
        @SuppressWarnings("unchecked") public void setBonesToPeaches(boolean v) { W.emit("setBonesToPeaches", pname, v); d().put("bonesToPeaches", v); }
        public int getSolvedMazes() { W.emit("getSolvedMazes", pname); return W.num(d(), "solvedMazes", 0); }
        @SuppressWarnings("unchecked") public void setSolvedMazes(int v) { W.emit("setSolvedMazes", pname, v); d().put("solvedMazes", (long) v); }
    }
    public final class SavedData { public ActivityData getActivityData() { return new ActivityData(); } }
    public SavedData getSavedData() { return new SavedData(); }

    public final class DialogueInterpreter {
        public void sendDialogue(String... lines) { W.emit("sendDialogue", pname, W.list((Object[]) lines)); }
        @SuppressWarnings("unchecked")
        public boolean open(int id, Object... args) {
            JSONArray a = new JSONArray();
            for (Object o : args) a.add(o instanceof Node ? W.list("node", ((Node) o).getId()) : o instanceof Boolean ? o : "plugin");
            W.emit("openDialogue", pname, id, a); return true;
        }
        public Object getDialogue() { W.emit("getDialogue", pname); return W.flag(d(), "dialogue") ? new Object() : null; }
        public void addAction(DialogueAction action) { W.emit("addAction", pname); actions.add(action); }
    }
    public DialogueInterpreter getDialogueInterpreter() { return new DialogueInterpreter(); }

    public final class InterfaceManager {
        public void openOverlay(Component c) { W.emit("openOverlay", pname, c.id); }
        public void closeOverlay() { W.emit("closeOverlay", pname); }
        public boolean open(Component c) { W.emit("openInterface", pname, c.id); objects.put("component", c); return true; }
    }
    public InterfaceManager getInterfaceManager() { return new InterfaceManager(); }

    public final class PacketDispatch {
        public void sendMessage(String m) { W.emit("message", pname, m); }
        public void sendString(String s, int iface, int child) { W.emit("sendString", pname, s, iface, child); }
        public void sendInterfaceConfig(int iface, int child, boolean hidden) { W.emit("interfaceConfig", pname, iface, child, hidden); }
        public void sendPositionedGraphics(Graphics g, Location l) { W.emit("positionedGraphics", pname, g.id, l.getX(), l.getY(), l.getZ()); }
    }
    public PacketDispatch getPacketDispatch() { return new PacketDispatch(); }

    public final class Properties { public void setSpawnLocation(Location l) { W.emit("setSpawnLocation", pname, l.getX(), l.getY(), l.getZ()); } }
    public Properties getProperties() { return new Properties(); }

    private static boolean silent(String key) { return key.equals("tele-zone"); }
    private static Object shown(Object v) { return v instanceof Integer || v instanceof Boolean || v instanceof String || v == null ? v : "object"; }
    public void setAttribute(String key, Object value) { if (!silent(key)) W.emit("setAttribute", pname, key, shown(value)); objects.put(key, value); }
    @SuppressWarnings("unchecked")
    public <T> T getAttribute(String key, T fail) {
        if (!silent(key)) W.emit("getAttribute", pname, key, shown(fail));
        if (objects.containsKey(key)) return (T) objects.get(key);
        Object v = ((JSONObject) d().get("attributes")).get(key);
        if (v instanceof Long) v = ((Long) v).intValue();
        return v == null ? fail : (T) v;
    }
    public void removeAttribute(String key) { W.emit("removeAttribute", pname, key); objects.remove(key); ((JSONObject) d().get("attributes")).remove(key); }
}
