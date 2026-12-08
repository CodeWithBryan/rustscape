package oracle;

import core.game.node.entity.impl.ForceMovement;
import core.game.node.entity.npc.NPC;
import core.game.node.entity.player.Player;
import core.game.system.task.Pulse;
import core.game.world.map.Location;
import core.game.world.update.flag.context.Animation;
import core.game.world.update.flag.context.ForceMoveCtx;
import java.util.ArrayList;
import java.util.List;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;

/**
 * The recording world of one case. Answers come from the case's declared
 * state; they are service inputs, not ports of the original subsystems.
 */
public final class W {
    /** An item or NPC node of the case: only its id is read. */
    public static final class Thing extends core.game.node.Node {
        public Thing(int id) { super(null, null); this.id = id; }
    }
    /** The listener handlers registered this case, by "TYPE:id:option" ("dest:" first for an override). */
    public static final java.util.Map<String, Object> listeners = new java.util.HashMap<>();
    /** InteractionListener's on/setDest: recorded with the class, the type, the ids, the options and the handler's class. */
    @SuppressWarnings("unchecked")
    public static void listen(String kind, Object owner, String type, int[] ids, String[] options, Object handler) {
        JSONArray opts = new JSONArray();
        for (String o : options) opts.add(o);
        emit("listen", kind, owner.getClass().getName(), type, ints(ids), opts, handler.getClass().getName());
        for (int id : ids)
            for (String o : options)
                listeners.put((kind.startsWith("dest") ? "dest:" : "") + type + ":" + id + ":" + o.toLowerCase(), handler);
    }
    @SuppressWarnings("unchecked")
    public static JSONArray ints(int[] values) {
        JSONArray all = new JSONArray();
        for (int v : values) all.add(v);
        return all;
    }
    /** AnimationDefinition's cycles: the case's "cycles" by id, else 1. */
    public static int cycles(int id) {
        Object all = state.get("cycles");
        Object v = all == null ? null : ((JSONObject) all).get(Integer.toString(id));
        return v == null ? 1 : ((Number) v).intValue();
    }
    /** Whether the case's "equipped" lists the item. */
    public static boolean equipped(int id) {
        Object all = state.get("equipped");
        if (all == null) return false;
        for (Object o : (JSONArray) all) if (((Number) o).intValue() == id) return true;
        return false;
    }
    /** A skill's dynamic level: the case's "levels" by skill, else its "level". */
    public static int levelOf(int skill) {
        Object all = state.get("levels");
        Object v = all == null ? null : ((JSONObject) all).get(Integer.toString(skill));
        return v == null ? number("level") : ((Number) v).intValue();
    }
    /** A packet context: MinimapStateContext's player and state. */
    public static Object describeContext(Object c) {
        if (c instanceof core.net.packet.context.PlayerContext)
            return list(label(((core.net.packet.context.PlayerContext) c).getPlayer()));
        if (c instanceof core.net.packet.context.CameraContext) {
            core.net.packet.context.CameraContext k = (core.net.packet.context.CameraContext) c;
            return list(label(k.player), k.type.name(), k.x, k.y, k.height, k.speed, k.zoomSpeed);
        }
        core.net.packet.context.MinimapStateContext m = (core.net.packet.context.MinimapStateContext) c;
        return list(label(m.getPlayer()), m.getState());
    }
    /** The case's "tickets": the inventory's ticket count. */
    public static int tickets() { return state.containsKey("tickets") ? number("tickets") : 0; }
    /** RandomFunction.randomize's answers: the case's "rz" in order, then 0. */
    public static int randomized;
    public static int nextRandomize() {
        Object all = state.get("rz");
        if (!(all instanceof JSONArray) || randomized >= ((JSONArray) all).size()) return 0;
        return ((Number) ((JSONArray) all).get(randomized++)).intValue();
    }
    public static Player player;
    public static final List<NPC> npcs = new ArrayList<>();
    public static final List<Pulse> pulses = new ArrayList<>();
    public static Object extension;
    /** The scripts queueScript was given this case, by "sI". */
    public static final List<kotlin.jvm.functions.Function1<Integer, Boolean>> scripts = new ArrayList<>();
    public static String script(kotlin.jvm.functions.Function1<Integer, Boolean> s) {
        scripts.add(s);
        return "s" + (scripts.size() - 1);
    }
    /** Whether the case's "quests" lists the quest as complete. */
    public static boolean quest(String name) {
        Object all = state.get("quests");
        return all != null && ((JSONArray) all).contains(name);
    }
    /** RegionManager.getObject of a rotated object: the case's "objects" entry [id, rotation], else null. */
    public static int[] rotatedObjectAt(Location l) {
        Object all = state.get("objects");
        if (all == null) return null;
        Object v = ((JSONObject) all).get(l.getX() + "," + l.getY() + "," + l.getZ());
        if (!(v instanceof JSONArray)) return null;
        JSONArray a = (JSONArray) v;
        if (a.size() > 2) return new int[] { ((Number) a.get(0)).intValue(), ((Number) a.get(1)).intValue(), ((Number) a.get(2)).intValue() };
        return new int[] { ((Number) a.get(0)).intValue(), ((Number) a.get(1)).intValue() };
    }
    /** The case's map `key` by the id, else `fail`. */
    public static int intEntry(String key, int id, int fail) {
        Object all = state.get(key);
        Object v = all == null ? null : ((JSONObject) all).get(Integer.toString(id));
        return v == null ? fail : ((Number) v).intValue();
    }
    /** RegionManager.getObject: the case's declared "objects" ("x,y,z" to an id). */
    public static Integer objectAt(Location l) {
        Object all = state.get("objects");
        if (all == null) return null;
        Object id = ((JSONObject) all).get(l.getX() + "," + l.getY() + "," + l.getZ());
        return id == null ? null : ((Number) id).intValue();
    }
    /** The option handlers put on scenery definitions this case, by "id:option:name". */
    public static final java.util.Map<String, Object> handlers = new java.util.HashMap<>();
    public static JSONObject state;
    /** The case's "locals" made into NPCs (once per case), for getLocalNPCs. */
    public static List<NPC> locals;
    public static List<NPC> locals() {
        if (locals == null) {
            locals = new ArrayList<>();
            Object all = state.get("locals");
            if (all != null)
                for (Object o : (JSONArray) all) {
                    JSONArray a = (JSONArray) o;
                    NPC npc = new NPC(((Number) a.get(0)).intValue());
                    npc.place(new Location(((Number) a.get(1)).intValue(), ((Number) a.get(2)).intValue(), ((Number) a.get(3)).intValue()));
                    locals.add(npc);
                }
        }
        return new ArrayList<>(locals);
    }
    /** The inventory's count of an item: the case's "held" by id, else 0. */
    public static int held(int id) { return intEntry("held", id, 0); }
    /** A node argument: an entity's label, or a scenery as ["scenery", id, [x, y, z]]. */
    public static Object node(core.game.node.Node n) {
        if (n instanceof core.game.node.scenery.Scenery) return list("scenery", n.getId(), loc(n.getLocation()));
        return label(n);
    }
    /** ContentAPI's attribute store, by entity: the case's "store" holds the player's first values. */
    private static final java.util.Map<Object, java.util.Map<String, Object>> STORE = new java.util.IdentityHashMap<>();
    public static void resetStore() { STORE.clear(); locals = null; }
    private static java.util.Map<String, Object> storeOf(Object entity) {
        java.util.Map<String, Object> m = STORE.get(entity);
        if (m == null) {
            m = new java.util.HashMap<>();
            Object initial = state.get("store");
            if (entity == player && initial != null)
                for (Object k : ((JSONObject) initial).keySet()) {
                    Object v = ((JSONObject) initial).get(k);
                    m.put((String) k, v instanceof Number && !(v instanceof Long && ((Long) v) > Integer.MAX_VALUE) ? (Object) ((Number) v).intValue() : v);
                }
            STORE.put(entity, m);
        }
        return m;
    }
    public static Object stored(Object entity, String key) { return storeOf(entity).get(key); }
    public static void store(Object entity, String key, Object value) { storeOf(entity).put(key, value); }
    public static void unstore(Object entity, String key) { storeOf(entity).remove(key); }
    /** A stored value as recorded: an entity's label, "millis" for a Long (only System.currentTimeMillis() is one
     *  here), else the value. */
    public static Object value(Object v) {
        if (v instanceof core.game.node.entity.Entity) return label(v);
        if (v instanceof Long) return "millis";
        return v;
    }
    public static JSONArray trace;

    @SuppressWarnings("unchecked")
    public static void emit(String name, Object... args) {
        JSONArray row = new JSONArray();
        row.add(name);
        for (Object a : args) row.add(a);
        trace.add(row);
    }
    @SuppressWarnings("unchecked")
    public static JSONArray list(Object... values) {
        JSONArray row = new JSONArray();
        for (Object v : values) row.add(v);
        return row;
    }
    public static String bits(double value) { return String.format("d:%016x", Double.doubleToRawLongBits(value)); }
    public static int number(String key) { return ((Number) state.get(key)).intValue(); }
    public static int duration(int id) {
        Object v = ((JSONObject) state.get("durations")).get(Integer.toString(id));
        return v == null ? 1 : ((Number) v).intValue();
    }
    public static Location place(Object v) {
        JSONArray a = (JSONArray) v;
        if (a == null) return null;
        return new Location(((Number) a.get(0)).intValue(), ((Number) a.get(1)).intValue(), ((Number) a.get(2)).intValue());
    }
    /** The player's declared location. */
    public static Location at() { return place(state.get("at")); }
    public static Object loc(Location l) { return l == null ? null : list(l.getX(), l.getY(), l.getZ()); }
    /** An entity or node label: "p" the player, "nI" the I-th NPC made, a location's coordinates. */
    public static Object label(Object o) {
        if (o == null) return null;
        if (o == player) return "p";
        for (int i = 0; i < npcs.size(); i++) if (npcs.get(i) == o) return "n" + i;
        if (o instanceof Location) return loc((Location) o);
        throw new IllegalStateException("unknown node " + o.getClass().getName());
    }
    public static Object anim(Animation a) { return a == null ? null : list(a.getId(), a.getPriority().name()); }
    public static Object context(Object c) {
        ForceMoveCtx ctx = (ForceMoveCtx) c;
        return list(loc(ctx.getStart()), loc(ctx.getDest()), ctx.getStartArrive(), ctx.getDestArrive(), ctx.getDirection().name());
    }
    /** A pulse's label "kI" by its first sight. */
    public static String keep(Pulse p) {
        for (int i = 0; i < pulses.size(); i++) if (pulses.get(i) == p) return "k" + i;
        pulses.add(p);
        return "k" + (pulses.size() - 1);
    }
    private static Object field(Class<?> owner, Object of, String name) throws ReflectiveOperationException {
        java.lang.reflect.Field f = owner.getDeclaredField(name);
        f.setAccessible(true);
        return f.get(of);
    }
    private static boolean hasCounter(Class<?> c) {
        try {
            c.getDeclaredField("counter");
            return true;
        } catch (NoSuchFieldException e) {
            return false;
        }
    }
    /** Each kept pulse: its class, its delay and, for a movement, whether it runs, its speeds and direction. */
    @SuppressWarnings("unchecked")
    public static JSONArray describe() {
        JSONArray all = new JSONArray();
        for (Pulse p : pulses) {
            JSONArray row = list(p.getClass().getName(), p.getDelay());
            if (p instanceof ForceMovement) {
                try {
                    row.add(p.isRunning());
                    row.add(field(ForceMovement.class, p, "commenceSpeed"));
                    row.add(field(ForceMovement.class, p, "pathSpeed"));
                    Object d = field(ForceMovement.class, p, "direction");
                    row.add(d == null ? null : ((Enum<?>) d).name());
                } catch (ReflectiveOperationException e) {
                    throw new IllegalStateException(e);
                }
            } else if (hasCounter(p.getClass())) {
                try {
                    row.add(field(p.getClass(), p, "counter"));
                } catch (ReflectiveOperationException e) {
                    throw new IllegalStateException(e);
                }
            } else if (p instanceof core.game.interaction.MovementPulse) {
                row.add(loc(((core.game.interaction.MovementPulse) p).destination));
            }
            all.add(row);
        }
        return all;
    }
}
