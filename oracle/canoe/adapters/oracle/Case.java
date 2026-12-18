package oracle;

import content.global.travel.canoe.CanoeListener;
import core.game.component.Component;
import core.game.node.entity.player.Player;
import core.game.node.scenery.Scenery;
import kotlin.jvm.functions.Function1;
import kotlin.jvm.functions.Function2;
import kotlin.jvm.functions.Function6;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;
import org.json.simple.parser.JSONParser;

/** Drives CanoeListener over the recording world for one case (in a fresh class loader). */
public final class Case {
    private static final Player PLAYER = new Player();

    /** Thread.threadLocalRandomSeed, which RandomFunction.randomDouble draws from (ThreadLocalRandom). */
    private static final sun.misc.Unsafe U;
    private static final long SEED;
    static {
        try {
            java.lang.reflect.Field f = sun.misc.Unsafe.class.getDeclaredField("theUnsafe");
            f.setAccessible(true);
            U = (sun.misc.Unsafe) f.get(null);
            SEED = U.objectFieldOffset(Thread.class.getDeclaredField("threadLocalRandomSeed"));
        } catch (ReflectiveOperationException e) {
            throw new ExceptionInInitializerError(e);
        }
    }

    @SuppressWarnings("unchecked")
    public static String run(String line) throws Throwable {
        JSONObject c = (JSONObject) new JSONParser().parse(line);
        W.state = (JSONObject) new JSONParser().parse(((JSONObject) c.get("state")).toJSONString());
        java.util.concurrent.ThreadLocalRandom.current();
        U.putLong(Thread.currentThread(), SEED, ((Number) W.state.get("tlrSeed")).longValue());
        JSONArray results = new JSONArray();
        for (Object o : (JSONArray) c.get("ops")) {
            JSONObject op = (JSONObject) o;
            W.trace = new JSONArray();
            JSONObject result = new JSONObject();
            try {
                result.put("result", op(op));
            } catch (RuntimeException e) {
                result.put("throws", e instanceof NullPointerException ? "Null" : e.getClass().getName());
            }
            result.put("trace", W.trace);
            results.add(result);
        }
        c.put("expected", results);
        return c.toJSONString();
    }

    private static int num(JSONObject op, String key) {
        return W.num(op.get(key));
    }

    @SuppressWarnings("unchecked")
    private static Object op(JSONObject op) throws Throwable {
        String kind = (String) op.get("op");
        switch (kind) {
            case "init": {
                // The class scan: the destination overrides, the listeners, the interface listeners.
                W.registrations = new JSONArray();
                CanoeListener listener = new CanoeListener();
                listener.defineDestinationOverrides();
                listener.defineListeners();
                listener.defineInterfaceListeners();
                return W.registrations;
            }
            case "handle":
            case "dest": {
                String key = (kind.equals("dest") ? "dest|" : "") + "SCENERY|" + num(op, "id") + "|" + op.get("option");
                Object h = W.handlers.get(key);
                if (h == null) return "unregistered";
                Scenery node = new Scenery(num(op, "id"), W.toLoc(op.get("at")));
                Object out = ((Function2<Object, Object, Object>) h).invoke(PLAYER, node);
                return kind.equals("dest") ? W.loc((core.game.world.map.Location) out) : out;
            }
            case "iface.open": {
                Object h = W.ifaceOpen.get(num(op, "id"));
                if (h == null) return "unregistered";
                return ((Function2<Object, Object, Object>) h).invoke(PLAYER, new Component(num(op, "id")));
            }
            case "iface.button": {
                Object h = W.ifaceOn.get(num(op, "id"));
                if (h == null) return "unregistered";
                return ((Function6<Object, Object, Object, Object, Object, Object, Object>) h)
                    .invoke(PLAYER, new Component(num(op, "id")), num(op, "opcode"), num(op, "button"), -1, -1);
            }
            case "script": {
                if (num(op, "k") >= W.scripts.size()) return "no script";
                return W.scripts.get(num(op, "k")).invoke(num(op, "stage"));
            }
            case "pulse": {
                if (num(op, "k") >= W.pulses.size()) return "no pulse";
                return W.pulses.get(num(op, "k")).pulse();
            }
            case "move": {
                W.state.put("at", op.get("at"));
                return null;
            }
            default:
                throw new IllegalArgumentException(kind);
        }
    }
}
