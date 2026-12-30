package core.game.node.entity.player;

import core.game.component.Component;
import core.game.dialogue.DialoguePlugin;
import core.game.dialogue.FacialExpression;
import core.game.node.entity.Entity;
import core.game.node.entity.player.link.quest.QuestRepository;
import core.game.node.entity.skill.Skills;
import core.game.node.item.Item;
import core.game.world.map.Location;
import java.util.HashMap;
import java.util.Map;
import oracle.W;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;

/**
 * Adapter: a player of the case ("players": name, at, levels, inventory, bank, equipment, attributes, varbits, quests).
 * Each member records its call under the player's name and answers from that state. Not a port.
 */
public class Player extends Entity {
    public final Map<Integer, Integer> levels = new HashMap<>();
    public final Map<Integer, Integer> held = new HashMap<>();
    public final Map<Integer, Integer> banked = new HashMap<>();
    public final Map<Integer, Integer> worn = new HashMap<>();
    public final Map<String, Object> attributes = new HashMap<>();
    public final Map<Integer, Integer> varbits = new HashMap<>();
    public final Map<Integer, Integer> quests = new HashMap<>();
    /** The quests whose requirements (hasRequirement) the case declares met. */
    public final java.util.Set<String> requirements = new java.util.HashSet<>();
    /** The script queueScript queued last (null once it answered true). */
    public kotlin.jvm.functions.Function1<Integer, Boolean> script;
    /** The registered timers by class. */
    public final Map<Class<?>, Object> timers = new HashMap<>();

    @SuppressWarnings("unchecked")
    private static void ints(JSONObject s, String key, Map<Integer, Integer> into) {
        JSONObject o = (JSONObject) s.get(key);
        if (o != null) for (Object e : o.entrySet()) {
            Map.Entry<String, Object> v = (Map.Entry<String, Object>) e;
            into.put(Integer.parseInt(v.getKey()), ((Number) v.getValue()).intValue());
        }
    }

    @SuppressWarnings("unchecked")
    public Player(JSONObject s) {
        super((String) s.get("name"), at(s));
        ints(s, "levels", levels);
        ints(s, "inventory", held);
        ints(s, "bank", banked);
        ints(s, "equipment", worn);
        ints(s, "varbits", varbits);
        ints(s, "quests", quests);
        JSONArray reqs = (JSONArray) s.get("requirements");
        if (reqs != null) for (Object r : reqs) requirements.add((String) r);
        JSONObject attrs = (JSONObject) s.get("attributes");
        if (attrs != null) for (Object e : attrs.entrySet()) {
            Map.Entry<String, Object> v = (Map.Entry<String, Object>) e;
            Object value = v.getValue();
            attributes.put(v.getKey(), value instanceof Long ? (Object) ((Long) value).intValue() : value);
        }
    }
    private static Location at(JSONObject s) {
        JSONArray a = (JSONArray) s.get("at");
        if (a == null) return new Location(3222, 3218, 0);
        return new Location(((Number) a.get(0)).intValue(), ((Number) a.get(1)).intValue(), ((Number) a.get(2)).intValue());
    }
    @Override public int getId() { return 0; }
    public int level(int skill) { return levels.getOrDefault(skill, 1); }
    public String getUsername() { return name; }
    public String getName() { return name; }

    private static String key(String k) { return k.startsWith("/save:") ? k.substring(6) : k; }
    public void setAttribute(String k, Object value) {
        W.emit("setAttribute", name, k, value);
        attributes.put(key(k), value);
    }
    @SuppressWarnings("unchecked")
    public <T> T getAttribute(String k, T fallback) {
        Object v = attributes.get(key(k));
        return v == null ? fallback : (T) v;
    }
    public <T> T getAttribute(String k) { return getAttribute(k, null); }
    public void removeAttribute(String k) {
        W.emit("removeAttribute", name, k);
        attributes.remove(key(k));
    }
    public void sendMessage(String text) { W.emit("message", name, text); }
    public void sendMessages(String... texts) { for (String t : texts) W.emit("message", name, t); }
    /** Player.debug: the attribute check is the player's own; recorded as asked. */
    public void debug(String text) { W.emit("debug", name, text); }

    public final Skills skills = new Skills(this);
    public Skills getSkills() { return skills; }
    public final DialogueInterpreter dialogueInterpreter = new DialogueInterpreter();
    public DialogueInterpreter getDialogueInterpreter() { return dialogueInterpreter; }
    private final Container inv = new Container("inventory", held);
    public Container getInventory() { return inv; }
    private final Container bank = new Container("bank", banked);
    public Container getBank() { return bank; }
    private final Container equipment = new Container("equipment", worn);
    public Container getEquipment() { return equipment; }
    public final QuestRepository questRepository = new QuestRepository(this);
    public QuestRepository getQuestRepository() { return questRepository; }
    public final PacketDispatch packetDispatch = new PacketDispatch();
    public PacketDispatch getPacketDispatch() { return packetDispatch; }

    public final class DialogueInterpreter {
        public DialoguePlugin current;
        public Component sendDialogue(String... messages) { W.emit("dialogue", name, W.lines(messages)); return null; }
        public Component sendOptions(Object title, String... options) { W.emit("options", name, title, W.lines(options)); return null; }
        public Component sendDialogues(Entity entity, FacialExpression expression, String... messages) {
            W.emit("entityDialogue", name, entity == null ? null : entity.name, expression == null ? null : expression.name(), W.lines(messages));
            return null;
        }
        public Component sendItemMessage(int id, String... messages) { W.emit("itemMessage", name, id, W.lines(messages)); return null; }
        public void close() { W.emit("close", name); current = null; }
        /** DialogueInterpreter.open(key, args): a new instance of the registered plugin, kept while its open answers true. */
        public boolean open(int key, Object... args) {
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
    public final class Container {
        private final String kind;
        private final Map<Integer, Integer> items;
        Container(String kind, Map<Integer, Integer> items) { this.kind = kind; this.items = items; }
        public int getAmount(int id) { return items.getOrDefault(id, 0); }
        public boolean contains(int id, int amount) { return items.getOrDefault(id, 0) >= amount; }
        public boolean containsItem(Item item) { return contains(item.getId(), item.getAmount()); }
        public boolean remove(Item... list) {
            Item item = list[0];
            int have = items.getOrDefault(item.getId(), 0);
            boolean ok = have >= item.getAmount();
            if (ok) items.put(item.getId(), have - item.getAmount());
            W.emit("remove", name, kind, item.getId(), item.getAmount(), ok);
            return ok;
        }
        public boolean add(Item... list) {
            Item item = list[0];
            boolean ok = !W.state.containsKey("inventoryFull") || !Boolean.TRUE.equals(W.state.get("inventoryFull"));
            if (ok) items.put(item.getId(), items.getOrDefault(item.getId(), 0) + item.getAmount());
            W.emit("add", name, kind, item.getId(), item.getAmount(), ok);
            return ok;
        }
    }
    public final class PacketDispatch {
        public void sendString(String text, int iface, int child) { W.emit("string", name, text, iface, child); }
    }
}
