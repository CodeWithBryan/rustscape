package oracle;

import core.game.component.Component;
import core.game.dialogue.DialoguePlugin;
import core.game.event.Event;
import core.game.event.EventHook;
import core.game.node.Node;
import core.game.node.entity.Entity;
import core.game.node.entity.npc.NPC;
import core.game.node.entity.player.link.prayer.PrayerType;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;
import org.json.simple.parser.JSONParser;

import java.lang.reflect.Constructor;
import java.lang.reflect.Field;
import java.lang.reflect.Method;
import java.util.*;

/**
 * Runs one entity-events case (Boot gives every case a class loader of its own): Entity's original hook, unhook and
 * dispatch members over the unchanged event classes, with scripted hooks. Each hook carries one action list per
 * call; a call beyond its script does nothing more than record itself. {@code failAt} makes the n-th hook call throw
 * right after it is recorded.
 */
public final class Support {
    public static final class Failure extends IllegalStateException {
        public Failure() { super("injected"); }
    }

    /** A content hook: records each call, then runs the action list of that call. */
    public static final class ScriptHook implements EventHook<Event> {
        final String name;
        final JSONArray script;
        int calls;
        ScriptHook(String name, JSONArray script) { this.name = name; this.script = script; }
        @Override public void process(Entity entity, Event event) { Support.process(this, entity, event); }
    }

    static List<Object> events;
    static int calls, failAt;
    static final List<Entity> entities = new ArrayList<>();
    static final Map<String, ScriptHook> hooks = new LinkedHashMap<>();
    static final IdentityHashMap<Object, String> made = new IdentityHashMap<>();
    static int eventCount;

    static int num(Object o) { return ((Number) o).intValue(); }

    static void record(Object... row) { events.add(new ArrayList<>(Arrays.asList(row))); }

    static void process(ScriptHook hook, Entity entity, Event event) {
        int call = hook.calls++;
        record("process", hook.name, name(entity), made.get(event), event.getClass().getSimpleName());
        calls++;
        if (calls == failAt) throw new Failure();
        if (call < hook.script.size()) {
            for (Object action : (JSONArray) hook.script.get(call)) run((JSONArray) action);
        }
    }

    static String name(Entity e) { return "e" + entities.indexOf(e); }

    static Class<?> type(String name) throws ClassNotFoundException {
        if (name.equals("Event")) return Event.class;
        if (name.equals("Object")) return Object.class;
        return Class.forName("core.game.event." + name);
    }

    static Object arg(Object spec, Class<?> type) {
        if (type == int.class) return num(spec);
        if (type == double.class) return ((Number) spec).doubleValue();
        if (type == String.class) return spec;
        JSONArray a = (JSONArray) spec;
        String kind = (String) a.get(0);
        switch (kind) {
            case "node": return new Node("node" + a.get(1));
            case "npc": return new NPC("npc" + a.get(1));
            case "entity": return entities.get(num(a.get(1)));
            case "component": return new Component(num(a.get(1)));
            case "dialogue": return new DialoguePlugin();
            case "prayer": return PrayerType.valueOf((String) a.get(1));
            default: throw new IllegalArgumentException(kind);
        }
    }

    /** A new instance of the event the spec names, through its primary constructor. */
    static Event event(JSONArray spec) throws Exception {
        Class<?> c = type((String) spec.get(0));
        for (Constructor<?> k : c.getConstructors()) {
            if (k.isSynthetic() || k.getParameterCount() != spec.size() - 1) continue;
            Class<?>[] types = k.getParameterTypes();
            boolean marker = types.length > 0 && types[types.length - 1].getName().equals("kotlin.jvm.internal.DefaultConstructorMarker");
            if (marker) continue;
            Object[] args = new Object[types.length];
            for (int i = 0; i < types.length; i++) args[i] = arg(spec.get(i + 1), types[i]);
            Event e = (Event) k.newInstance(args);
            made.put(e, "v" + eventCount++);
            return e;
        }
        throw new IllegalArgumentException("no constructor " + spec);
    }

    static void run(JSONArray op) {
        String kind = (String) op.get(0);
        try {
            switch (kind) {
                case "hook": {
                    record("hook", op.get(1), op.get(2), op.get(3));
                    entities.get(num(op.get(1))).hook(type((String) op.get(2)), hooks.get(op.get(3)));
                    break;
                }
                case "hookApi": {
                    record("hookApi", op.get(1), op.get(2), op.get(3));
                    Method getter = Class.forName("core.api.Event").getMethod("get" + op.get(2));
                    Class<?> c = (Class<?>) getter.invoke(null);
                    record("class", c.getSimpleName());
                    entities.get(num(op.get(1))).hook(c, hooks.get(op.get(3)));
                    break;
                }
                case "hookEvent": {
                    Event e = event((JSONArray) op.get(2));
                    record("hookEvent", op.get(1), made.get(e), op.get(3));
                    entities.get(num(op.get(1))).hook(e, hooks.get(op.get(3)));
                    break;
                }
                case "unhook": {
                    record("unhook", op.get(1), op.get(2));
                    entities.get(num(op.get(1))).unhook(hooks.get(op.get(2)));
                    break;
                }
                case "dispatch": {
                    Event e = event((JSONArray) op.get(2));
                    record("dispatch", op.get(1), made.get(e), e.getClass().getSimpleName());
                    entities.get(num(op.get(1))).dispatch(e);
                    record("dispatched", op.get(1), made.get(e));
                    break;
                }
                case "throw": {
                    record("throw");
                    throw new IllegalStateException("scripted");
                }
                default: throw new IllegalArgumentException(kind);
            }
        } catch (RuntimeException e) {
            throw e;
        } catch (java.lang.reflect.InvocationTargetException e) {
            throw new RuntimeException(e.getCause());
        } catch (Exception e) {
            throw new RuntimeException(e);
        }
    }

    @SuppressWarnings("unchecked")
    static Map<String, Object> snapshot() throws Exception {
        Field f = Entity.class.getDeclaredField("hooks");
        f.setAccessible(true);
        Map<String, Object> out = new LinkedHashMap<>();
        for (int i = 0; i < entities.size(); i++) {
            HashMap<Class<?>, ArrayList<EventHook>> map = (HashMap<Class<?>, ArrayList<EventHook>>) f.get(entities.get(i));
            TreeMap<String, Object> lists = new TreeMap<>();
            for (Map.Entry<Class<?>, ArrayList<EventHook>> en : map.entrySet()) {
                List<Object> names = new ArrayList<>();
                for (EventHook h : en.getValue()) names.add(((ScriptHook) h).name);
                lists.put(en.getKey().getSimpleName(), names);
            }
            List<Object> rows = new ArrayList<>();
            for (Map.Entry<String, Object> en : lists.entrySet()) rows.add(new ArrayList<>(Arrays.asList(en.getKey(), en.getValue())));
            out.put("e" + i, rows);
        }
        return out;
    }

    static String error(Throwable t) {
        while (t.getClass() == RuntimeException.class && t.getCause() != null) t = t.getCause();
        if (t instanceof Failure) return "Injected";
        if (t instanceof IllegalStateException && "scripted".equals(t.getMessage())) return "Scripted";
        return t.getClass().getName() + ": " + t.getMessage();
    }

    @SuppressWarnings("unchecked")
    public static String runCase(String line) throws Exception {
        JSONObject c = (JSONObject) new JSONParser().parse(line);
        failAt = c.containsKey("failAt") ? num(c.get("failAt")) : 0;
        for (int i = 0; i < num(c.get("entities")); i++) entities.add(new Entity("entity" + i));
        JSONObject scripts = (JSONObject) c.get("hooks");
        List<String> names = new ArrayList<>((Set<String>) scripts.keySet());
        Collections.sort(names);
        for (String n : names) hooks.put(n, new ScriptHook(n, (JSONArray) scripts.get(n)));
        List<Object> steps = new ArrayList<>();
        for (Object op : (JSONArray) c.get("ops")) {
            events = new ArrayList<>();
            Map<String, Object> step = new LinkedHashMap<>();
            try {
                run((JSONArray) op);
                step.put("error", null);
            } catch (Throwable t) {
                step.put("error", error(t));
            }
            step.put("events", events);
            step.put("hooks", snapshot());
            steps.add(step);
        }
        Map<String, Object> expected = new LinkedHashMap<>();
        expected.put("calls", calls);
        expected.put("steps", steps);
        JSONObject out = new JSONObject();
        out.putAll(c);
        out.put("expected", expected);
        return out.toJSONString();
    }
}
