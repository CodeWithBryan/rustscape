package oracle;

import content.minigame.pestcontrol.PestControlSession;
import core.game.activity.ActivityPlugin;
import core.game.node.entity.Entity;
import core.game.node.entity.npc.NPC;
import core.game.node.entity.player.Player;
import core.game.node.item.Item;
import core.game.node.scenery.Scenery;
import core.game.system.task.Pulse;
import core.game.world.map.Location;
import core.game.world.map.build.DynamicRegion;
import core.game.world.map.zone.ZoneBorders;
import java.util.ArrayList;
import java.util.HashSet;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.Set;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;

/**
 * The recording world of one case. Every adapter member that changes something records a trace row here; reads answer
 * from the world's state, which the case declares and the operations change. Random draws are the case's declared
 * values in order ("ints" for nextInt, taken modulo the bound; "bools" for nextBoolean; "rolls" for random(a, b),
 * else a; "randomizes" for randomize, else 0) and are recorded with their answers.
 *
 * The world: the players the case declares, in order; the NPCs in creation order ("n0", ...); the dynamic regions in
 * creation order (the k-th at base (6400 + 128k, 2560, 0) unless "bases" says otherwise); the scenery, which each new
 * region copies from the case's "objects" (local coordinates) and SceneryBuilder.replace changes; the pulses in
 * submission order, run by the "tick" operation after GameWorld's ticks advance.
 */
public final class W {
    public static JSONObject state;
    public static JSONArray trace = new JSONArray();
    private static int ints, bools, rolls, randomizes;
    public static int ticks;
    /** The hits `super.onImpact` leaves in the state (the op's superHits), or null. */
    public static int[] superHits;
    public static final List<Player> players = new ArrayList<>();
    public static final List<NPC> npcs = new ArrayList<>();
    public static final List<DynamicRegion> regions = new ArrayList<>();
    public static final List<Scenery> objects = new ArrayList<>();
    public static final List<Pulse> pulses = new ArrayList<>();
    public static final Set<Location> blocked = new HashSet<>();
    public static final Map<String, ActivityPlugin> activities = new LinkedHashMap<>();
    public static boolean noviceBots, intermediateBots;
    public static final Map<String, Object> plugins = new LinkedHashMap<>();

    public static void reset(JSONObject s) {
        state = s;
        ints = bools = rolls = randomizes = 0;
        ticks = num(s.get("ticks"), 0);
        players.clear();
        npcs.clear();
        regions.clear();
        objects.clear();
        pulses.clear();
        blocked.clear();
        activities.clear();
        plugins.clear();
        core.game.node.entity.npc.AbstractNPC.clearMapping();
        noviceBots = Boolean.TRUE.equals(s.get("noviceBots"));
        intermediateBots = Boolean.TRUE.equals(s.get("intermediateBots"));
        JSONArray b = (JSONArray) s.get("blocked");
        if (b != null) for (Object o : b) blocked.add(loc((JSONArray) o));
        JSONArray w = (JSONArray) s.get("world");
        if (w != null) for (Object o : w) objects.add(scenery((JSONArray) o, 0, 0));
        JSONArray ps = (JSONArray) s.get("players");
        if (ps != null) for (Object o : ps) players.add(new Player((JSONObject) o));
    }

    public static int num(Object o, int fail) { return o == null ? fail : ((Number) o).intValue(); }
    public static Location loc(JSONArray a) {
        return Location.create(num(a.get(0), 0), num(a.get(1), 0), a.size() > 2 ? num(a.get(2), 0) : 0);
    }
    /** [id, x, y, type, rotation] with x and y local to the base. */
    public static Scenery scenery(JSONArray a, int bx, int by) {
        return new Scenery(num(a.get(0), 0), Location.create(bx + num(a.get(1), 0), by + num(a.get(2), 0), 0), num(a.get(3), 10), num(a.get(4), 0));
    }

    public static int intOf(String map, int key, int fail) {
        JSONObject m = (JSONObject) state.get(map);
        return m == null ? fail : num(m.get(Integer.toString(key)), fail);
    }

    @SuppressWarnings("unchecked")
    public static void emit(String name, Object... args) {
        JSONArray row = new JSONArray();
        row.add(name);
        for (Object a : args) row.add(show(a));
        trace.add(row);
    }

    @SuppressWarnings("unchecked")
    public static Object show(Object v) {
        if (v == null) return null;
        if (v instanceof Entity) return ((Entity) v).handle;
        if (v instanceof Scenery) {
            Scenery o = (Scenery) v;
            JSONArray a = new JSONArray();
            a.add(o.getId()); a.add(o.getLocation().getX()); a.add(o.getLocation().getY()); a.add(o.getLocation().getZ());
            a.add(o.getType()); a.add(o.getRotation());
            return a;
        }
        if (v instanceof Location) {
            Location l = (Location) v;
            JSONArray a = new JSONArray();
            a.add(l.getX()); a.add(l.getY()); a.add(l.getZ());
            return a;
        }
        if (v instanceof PestControlSession) return regions.indexOf(((PestControlSession) v).getRegion());
        if (v instanceof DynamicRegion) return regions.indexOf(v);
        if (v instanceof ZoneBorders) return ((ZoneBorders) v).list();
        if (v instanceof Item) {
            JSONArray a = new JSONArray();
            a.add(((Item) v).getId()); a.add(((Item) v).getAmount());
            return a;
        }
        if (v instanceof Enum) return ((Enum<?>) v).name();
        if (v instanceof Object[]) {
            JSONArray a = new JSONArray();
            for (Object o : (Object[]) v) a.add(show(o));
            return a;
        }
        if (v instanceof List) {
            JSONArray a = new JSONArray();
            for (Object o : (List<?>) v) a.add(show(o));
            return a;
        }
        return v;
    }

    private static Object draw(String key, int index) {
        JSONArray a = (JSONArray) state.get(key);
        return a != null && index < a.size() ? a.get(index) : null;
    }
    public static int nextInt(int bound) {
        if (bound <= 0) throw new IllegalArgumentException("bound must be positive");
        int v = Math.floorMod(num(draw("ints", ints++), 0), bound);
        emit("nextInt", bound, v);
        return v;
    }
    public static boolean nextBoolean() {
        boolean v = Boolean.TRUE.equals(draw("bools", bools++));
        emit("nextBoolean", v);
        return v;
    }
    public static int random(int a, int b) {
        int v = num(draw("rolls", rolls++), a);
        emit("random", a, b, v);
        return v;
    }
    public static int randomize(int value) {
        int v = num(draw("randomizes", randomizes++), 0);
        emit("randomize", value, v);
        return v;
    }

    public static boolean within(Location a, Location b, int dist) {
        if (a.getZ() != b.getZ()) return false;
        int dx = a.getX() - b.getX(), dy = a.getY() - b.getY();
        return Math.sqrt((double) (dx * dx + dy * dy)) <= dist;
    }
    public static boolean inSquare(Location l, int rx, int ry) {
        return (l.getX() >> 6) == rx && (l.getY() >> 6) == ry;
    }
    public static Scenery objectAt(Location l) {
        for (Scenery o : objects) if (o.getLocation().equals(l)) return o;
        return null;
    }
}
