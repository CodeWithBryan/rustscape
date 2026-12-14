package core.game.node.entity.player;

import core.game.dialogue.DialogueInterpreter;
import core.game.node.entity.Entity;
import core.game.node.item.Item;
import core.game.world.map.Location;
import java.util.HashMap;
import java.util.Map;
import oracle.W;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;

/**
 * Adapter: a player of the case's declared state (name, location, active, inArena, magic, kolodionStage,
 * kolodionBoss, inventory, equipment, bank, space, attributes "mb-loc" [x, y, z] and "mb-dir" a Direction's name).
 * Effects record themselves; reads record nothing.
 */
public final class Player extends Entity {
    private final JSONObject s;
    private final java.util.List<Long> inventory = new java.util.ArrayList<>();
    private final Map<Class<?>, Object> extensions = new HashMap<>();
    private final Map<String, Object> attributes = new HashMap<>();
    private final DialogueInterpreter interpreter = new DialogueInterpreter(this);
    private int stage, boss;

    @SuppressWarnings("unchecked")
    public Player(JSONObject s) {
        super((String) s.get("name"), -1, location(s.get("location")));
        this.s = s;
        stage = n(s, "kolodionStage");
        boss = n(s, "kolodionBoss");
        if (s.get("inventory") != null) inventory.addAll((JSONArray) s.get("inventory"));
        JSONObject a = (JSONObject) s.get("attributes");
        if (a != null) {
            if (a.get("mb-loc") != null) attributes.put("mb-loc", location(a.get("mb-loc")));
            if (a.get("mb-dir") != null) attributes.put("mb-dir", core.game.world.map.Direction.valueOf((String) a.get("mb-dir")));
        }
    }
    private static int n(JSONObject s, String k) { return s.get(k) == null ? 0 : ((Number) s.get(k)).intValue(); }
    private static Location location(Object o) {
        if (o == null) return new Location(3105, 3934, 0);
        JSONArray a = (JSONArray) o;
        return new Location(((Number) a.get(0)).intValue(), ((Number) a.get(1)).intValue(), ((Number) a.get(2)).intValue());
    }
    private boolean in(String key, int id) {
        JSONArray a = (JSONArray) s.get(key);
        return a != null && a.contains((long) id);
    }

    @Override public boolean isActive() { return s.get("active") == null || (Boolean) s.get("active"); }
    public DialogueInterpreter getDialogueInterpreter() { return interpreter; }
    public void sendMessage(String text) { W.emit("message", name, text); }
    public void sendMessages(String... texts) { for (String t : texts) sendMessage(t); }
    public boolean hasItem(Item item) { return inventory.contains((long) item.getId()) || in("equipment", item.getId()) || in("bank", item.getId()); }

    @SuppressWarnings("unchecked")
    public <T> T getExtension(Class<T> c) { return (T) extensions.get(c); }
    public void addExtension(Class<?> c, Object o) { extensions.put(c, o); }
    public void removeExtension(Class<?> c) { extensions.remove(c); }

    @SuppressWarnings("unchecked")
    public <T> T getAttribute(String key, T fallback) { Object v = attributes.get(key); return v == null ? fallback : (T) v; }
    public void setAttribute(String key, Object value) {
        W.emit("setAttribute", name, key, value instanceof Location ? W.loc((Location) value) : value.toString());
        attributes.put(key, value);
    }
    public void removeAttribute(String key) { W.emit("removeAttribute", name, key); attributes.remove(key); }

    private final Saved saved = new Saved();
    public Saved getSavedData() { return saved; }
    public final class Saved {
        private final Activity activity = new Activity();
        public Activity getActivityData() { return activity; }
    }
    public final class Activity {
        public int getKolodionBoss() { return boss; }
        public void setKolodionBoss(int v) { W.emit("setBoss", name, v); boss = v; }
        public void setKolodionStage(int v) { W.emit("setStage", name, v); stage = v; }
        public boolean hasStartedKolodion() { return stage == 1; }
        public boolean hasKilledKolodion() { return stage >= 2; }
        public boolean hasRecievedKolodionReward() { return stage == 3; }
    }
    private final Dispatch dispatch = new Dispatch();
    public Dispatch getPacketDispatch() { return dispatch; }
    public final class Dispatch {
        public void sendPositionedGraphic(int id, int height, int delay, Location l) { W.emit("graphic", name, id, height, delay, W.loc(l)); }
    }
    private final Inventory inv = new Inventory();
    public Inventory getInventory() { return inv; }
    public final class Inventory {
        public boolean containsItems(Item... items) { for (Item i : items) if (!inventory.contains((long) i.getId())) return false; return true; }
        public boolean containsItem(Item i) { return inventory.contains((long) i.getId()); }
        public boolean remove(Item i) { W.emit("invRemove", name, i.getId()); return inventory.remove((Long) (long) i.getId()); }
        public boolean add(Item i) { W.emit("invAdd", name, i.getId()); inventory.add((long) i.getId()); return true; }
        public boolean hasSpaceFor(Item i) { return s.get("space") == null || (Boolean) s.get("space"); }
    }
    private final Equipment equipment = new Equipment();
    public Equipment getEquipment() { return equipment; }
    public final class Equipment {
        public boolean containsItem(Item i) { return in("equipment", i.getId()); }
    }
    private final Appearance appearance = new Appearance();
    public Appearance getAppearance() { return appearance; }
    public final class Appearance {
        public void setDefaultAnimations() { W.emit("defaultAnimations", name); }
        public void sync() { W.emit("sync", name); }
    }
    private final Skills skills = new Skills();
    public Skills getSkills() { return skills; }
    public final class Skills {
        public int getStaticLevel(int skill) { return skill == core.game.node.entity.skill.Skills.MAGIC ? n(s, "magic") : 1; }
    }
    private final Zones zones = new Zones();
    public Zones getZoneMonitor() { return zones; }
    public final class Zones {
        public boolean isInZone(String zone) { return "mage arena".equals(zone) && Boolean.TRUE.equals(s.get("inArena")); }
    }
}
