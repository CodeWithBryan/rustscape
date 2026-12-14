package core.game.node.entity.player;

import core.game.component.Component;
import core.game.dialogue.DialoguePlugin;
import core.game.dialogue.FacialExpression;
import core.game.node.entity.Entity;
import core.game.node.entity.player.link.IronmanMode;
import core.game.node.entity.skill.Skills;
import core.game.node.item.Item;
import core.game.system.task.Pulse;
import core.game.world.map.Location;
import core.game.world.update.flag.context.Animation;
import java.util.HashMap;
import java.util.Map;
import oracle.W;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;

/**
 * Adapter: a player of the case ("players": name, fishing, inventory, z, ironman, bankFull, attributes). Each member
 * records its call under the player's name and answers from that state. Not a port.
 */
public class Player extends Entity {
    public final int fishing;
    public final boolean ultimate, bankFull;
    public final Map<Integer, Integer> held = new HashMap<>();
    public final Map<String, Object> attributes = new HashMap<>();
    /** The pulse pulseManager.run last started (null once it answered true). */
    public Pulse pulse;
    /** Logout listeners by key. */
    public final Map<String, Object> logout = new HashMap<>();

    @SuppressWarnings("unchecked")
    public Player(JSONObject s) {
        super((String) s.get("name"), new Location(2672, 3170, s.get("z") == null ? 0 : ((Number) s.get("z")).intValue()));
        fishing = s.get("fishing") == null ? 1 : ((Number) s.get("fishing")).intValue();
        ultimate = Boolean.TRUE.equals(s.get("ultimate"));
        bankFull = Boolean.TRUE.equals(s.get("bankFull"));
        JSONObject inv = (JSONObject) s.get("inventory");
        if (inv != null) for (Object e : inv.entrySet()) {
            Map.Entry<String, Object> v = (Map.Entry<String, Object>) e;
            held.put(Integer.parseInt(v.getKey()), ((Number) v.getValue()).intValue());
        }
        JSONObject attrs = (JSONObject) s.get("attributes");
        if (attrs != null) for (Object e : attrs.entrySet()) {
            Map.Entry<String, Object> v = (Map.Entry<String, Object>) e;
            attributes.put(v.getKey(), ((Number) v.getValue()).intValue());
        }
    }
    @Override public int getId() { return 0; }

    private static String key(String k) { return k.startsWith("/save:") ? k.substring(6) : k; }
    public static Object repr(Object v) {
        if (v == null || v instanceof Number || v instanceof String || v instanceof Boolean) return v;
        return W.serial(v, "session");
    }
    public void setAttribute(String k, Object value) {
        W.emit("setAttribute", name, k, repr(value));
        attributes.put(key(k), value);
    }
    @SuppressWarnings("unchecked")
    public <T> T getAttribute(String k, T fallback) {
        Object v = attributes.get(key(k));
        return v == null ? fallback : (T) v;
    }
    public void removeAttribute(String k) {
        W.emit("removeAttribute", name, k);
        attributes.remove(key(k));
    }
    public void incrementAttribute(String k) {
        W.emit("increment", name, k);
        Object v = attributes.get(key(k));
        attributes.put(key(k), (v == null ? 0 : (Integer) v) + 1);
    }
    public void sendMessage(String text) { W.emit("message", name, text); }

    public final InterfaceManager interfaceManager = new InterfaceManager();
    public InterfaceManager getInterfaceManager() { return interfaceManager; }
    public final Skills skills = new Skills(this);
    public Skills getSkills() { return skills; }
    public final DialogueInterpreter dialogueInterpreter = new DialogueInterpreter();
    public DialogueInterpreter getDialogueInterpreter() { return dialogueInterpreter; }
    private final Inventory inv = new Inventory();
    public Inventory getInventory() { return inv; }
    public final PulseManager pulseManager = new PulseManager();
    public PulseManager getPulseManager() { return pulseManager; }
    public final Appearance appearance = new Appearance();
    public Appearance getAppearance() { return appearance; }
    public final PacketDispatch packetDispatch = new PacketDispatch();
    public PacketDispatch getPacketDispatch() { return packetDispatch; }
    public final IronmanManager ironmanManager = new IronmanManager();
    public IronmanManager getIronmanManager() { return ironmanManager; }

    public final class InterfaceManager {
        public void openOverlay(Component c) { W.emit("openOverlay", name, c.id); }
        public Component open(Component c) { W.emit("open", name, c.id); return c; }
        public void closeOverlay() { W.emit("closeOverlay", name); }
    }
    public final class DialogueInterpreter {
        public DialoguePlugin current;
        @SuppressWarnings("unchecked")
        private JSONArray lines(String... lines) {
            JSONArray a = new JSONArray();
            for (String l : lines) a.add(l);
            return a;
        }
        public Component sendDialogue(String... messages) { W.emit("dialogue", name, lines(messages)); return null; }
        public Component sendOptions(Object title, String... options) { W.emit("options", name, title, lines(options)); return null; }
        public Component sendDialogues(Entity entity, FacialExpression expression, String... messages) {
            W.emit("entityDialogue", name, entity.name, expression.name(), lines(messages));
            return null;
        }
        /** DialogueInterpreter.open(key): a new instance of the registered plugin, kept while its open answers true. */
        public boolean open(int key, Object... args) {
            W.emit("openDialogue", name, key);
            DialoguePlugin proto = W.dialogues.get(key);
            if (proto == null) return false;
            DialoguePlugin plugin = proto.newInstance(Player.this);
            current = plugin;
            if (!plugin.open(args)) {
                current = null;
                return false;
            }
            return true;
        }
    }
    public final class Inventory {
        public boolean remove(Item... items) {
            Item item = items[0];
            int have = held.getOrDefault(item.getId(), 0);
            boolean ok = have >= item.getAmount();
            if (ok) held.put(item.getId(), have - item.getAmount());
            W.emit("remove", name, item.getId(), item.getAmount(), ok);
            return ok;
        }
        public boolean add(Item... items) {
            Item item = items[0];
            boolean ok = !W.flag("inventoryFull");
            if (ok) held.put(item.getId(), held.getOrDefault(item.getId(), 0) + item.getAmount());
            W.emit("add", name, item.getId(), item.getAmount(), ok);
            return ok;
        }
    }
    public final class PulseManager {
        public void run(Pulse p) { W.emit("run", name, p.getClass().getName()); pulse = p; }
    }
    public final class Appearance {
        public void setAnimations(Animation a) { W.emit("setAnimations", name, a.getId()); }
        public void setDefaultAnimations() { W.emit("defaultAnimations", name); }
        public void sync() { W.emit("sync", name); }
    }
    public final class PacketDispatch {
        public void sendInterfaceConfig(int iface, int child, boolean hidden) { W.emit("interfaceConfig", name, iface, child, hidden); }
        public void sendString(String text, int iface, int child) { W.emit("string", name, text, iface, child); }
    }
    public final class IronmanManager {
        public IronmanMode getMode() { return ultimate ? IronmanMode.ULTIMATE : IronmanMode.NONE; }
    }
}
