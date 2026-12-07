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
