package core.game.node.entity.player;

import core.game.component.Component;
import core.game.dialogue.FacialExpression;
import core.game.node.entity.Entity;
import core.game.node.entity.player.info.Rights;
import core.game.node.entity.skill.Skills;
import core.game.node.item.Item;
import java.util.HashMap;
import java.util.Map;
import oracle.W;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;

/**
 * Adapter: a declared player ({"name", "loc", "combat", "admin", "connected", "active", "artificial", "familiar",
 * "points", "inventory" (id to amount), "adds" (Inventory.add's answers, then true), "poisoned", "attrs"}).
 */
public class Player extends Entity {
    public final String username;
    public boolean admin, connected, artificial, familiar, poisoned;
    public int points, overlay = -1, added;
    public JSONArray adds;
    public final Map<Integer, Integer> inventory = new HashMap<>();

    public Player(JSONObject o) {
        handle = username = (String) o.get("name");
        location = o.get("loc") == null ? core.game.world.map.Location.create(2657, 2646, 0) : W.loc((JSONArray) o.get("loc"));
        properties.combatLevel = W.num(o.get("combat"), 100);
        admin = Boolean.TRUE.equals(o.get("admin"));
        connected = !Boolean.FALSE.equals(o.get("connected"));
        active = !Boolean.FALSE.equals(o.get("active"));
        artificial = Boolean.TRUE.equals(o.get("artificial"));
        familiar = Boolean.TRUE.equals(o.get("familiar"));
        poisoned = Boolean.TRUE.equals(o.get("poisoned"));
        points = W.num(o.get("points"), 0);
        adds = (JSONArray) o.get("adds");
        skills = new Skills(this, 99, 99);
        JSONObject inv = (JSONObject) o.get("inventory");
        if (inv != null) for (Object k : inv.keySet()) inventory.put(Integer.parseInt((String) k), W.num(inv.get(k), 0));
        JSONObject attrs = (JSONObject) o.get("attrs");
        if (attrs != null) for (Object k : attrs.keySet()) attributes.put((String) k, W.num(attrs.get(k), 0));
    }

    public final class Session { public boolean isActive() { return connected; } }
    public final class PacketDispatch {
        public void sendMessage(String text) { W.emit("message", Player.this, text); }
        public void sendString(String text, int iface, int child) { W.emit("string", Player.this, iface, child, text); }
        public void sendInterfaceConfig(int iface, int child, boolean hidden) { W.emit("interfaceConfig", Player.this, iface, child, hidden); }
    }
    public final class InterfaceManager {
        public void openOverlay(Component c) { W.emit("overlay", Player.this, c.getId()); overlay = c.getId(); }
        public void closeOverlay() { W.emit("closeOverlay", Player.this); overlay = -1; }
        public Component getComponent(int id) { return overlay == id ? new Component(id) : null; }
    }
    public final class ActivityData {
        public int getPestPoints() { return points; }
        public void increasePestPoints(int n) { W.emit("increasePestPoints", Player.this, n); points += n; }
    }
    public final class SavedData {
        private final ActivityData activity = new ActivityData();
        public ActivityData getActivityData() { return activity; }
    }
    public final class FamiliarManager { public boolean hasFamiliar() { return familiar; } }
    public final class Inventory {
        public boolean add(Item item) {
            boolean v = adds != null && added < adds.size() ? Boolean.TRUE.equals(adds.get(added++)) : true;
            W.emit("add", Player.this, item.getId(), item.getAmount(), v);
            if (v) inventory.merge(item.getId(), item.getAmount(), Integer::sum);
            return v;
        }
        public boolean contains(int id, int amount) { return inventory.getOrDefault(id, 0) >= amount; }
        public boolean remove(Item item) {
            boolean v = contains(item.getId(), item.getAmount());
            W.emit("remove", Player.this, item.getId(), item.getAmount(), v);
            if (v) inventory.merge(item.getId(), -item.getAmount(), Integer::sum);
            return v;
        }
        public boolean replace(Item item, int slot) { W.emit("replaceItem", Player.this, false, item == null ? null : item.getId(), slot); return true; }
    }
    public final class Equipment {
        public boolean replace(Item item, int slot) { W.emit("replaceItem", Player.this, true, item == null ? null : item.getId(), slot); return true; }
    }
    public final class DialogueInterpreter {
        public boolean open(int id, Object... args) { W.emit("openDialogue", Player.this, id, args); return true; }
        public Object sendDialogues(int npc, FacialExpression face, String... lines) { W.emit("npcDialogue", Player.this, npc, face, lines); return null; }
    }

    private final Session session0 = new Session();
    private final PacketDispatch packets = new PacketDispatch();
    private final InterfaceManager interfaces = new InterfaceManager();
    private final SavedData saved = new SavedData();
    private final FamiliarManager familiars = new FamiliarManager();
    private final Inventory inv = new Inventory();
    private final Equipment equipment = new Equipment();
    private final DialogueInterpreter dialogues = new DialogueInterpreter();

    public Session getSession() { return session0; }
    public PacketDispatch getPacketDispatch() { return packets; }
    public InterfaceManager getInterfaceManager() { return interfaces; }
    public SavedData getSavedData() { return saved; }
    public FamiliarManager getFamiliarManager() { return familiars; }
    public Inventory getInventory() { return inv; }
    public Equipment getEquipment() { return equipment; }
    public DialogueInterpreter getDialogueInterpreter() { return dialogues; }
    public boolean isArtificial() { return artificial; }
    public String getUsername() { return username; }
    public Rights getRights() { return admin ? Rights.ADMINISTRATOR : Rights.REGULAR_PLAYER; }
    public void fullRestore() { W.emit("fullRestore", this); }
}
