package oracle;

import content.global.handlers.item.withitem.SoftclayPlugin;
import content.global.handlers.scenery.FieldPickingPlugin;
import content.global.handlers.scenery.MillingListener;
import core.game.interaction.NodeUsageEvent;
import core.game.interaction.OptionHandler;
import core.game.node.Node;
import core.game.node.item.Item;
import core.game.node.scenery.Scenery;
import java.io.BufferedReader;
import java.io.InputStreamReader;
import java.io.PrintStream;
import java.nio.charset.StandardCharsets;
import java.util.Map;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;
import org.json.simple.parser.JSONParser;

/** Drives the unmodified SoftclayPlugin, FieldPickingPlugin and MillingListener over the recording world. */
public final class Oracle {
    private static SoftclayPlugin clay;
    private static FieldPickingPlugin picking;
    /** The case's scenery node, made from its declared state when an op names one. */
    private static Scenery scenery;

    public static void main(String[] args) throws Throwable {
        JSONParser parser = new JSONParser();
        clay = new SoftclayPlugin();
        clay.newInstance(null);
        picking = new FieldPickingPlugin();
        picking.newInstance(null);
        new MillingListener().defineListeners();
        BufferedReader in = new BufferedReader(new InputStreamReader(System.in, StandardCharsets.UTF_8));
        PrintStream out = new PrintStream(System.out, false, "UTF-8");
        for (String line; (line = in.readLine()) != null; ) {
            if (line.isEmpty()) continue;
            JSONObject c = (JSONObject) parser.parse(line);
            c.put("expected", run(c));
            out.println(c.toJSONString());
        }
        out.flush();
    }

    @SuppressWarnings("unchecked")
    private static JSONArray run(JSONObject c) throws Exception {
        W.state = (JSONObject) new JSONParser().parse(((JSONObject) c.get("state")).toJSONString());
        W.pulse = null;
        W.handler = null;
        scenery = null;
        W.player.attributes.clear();
        JSONObject seeded = (JSONObject) W.state.get("attributes");
        if (seeded != null)
            for (Object e : seeded.entrySet()) {
                Map.Entry<String, Object> entry = (Map.Entry<String, Object>) e;
                W.player.attributes.put(entry.getKey(), ((Number) entry.getValue()).intValue());
            }
        JSONArray results = new JSONArray();
        for (Object o : (JSONArray) c.get("ops")) {
            JSONObject op = (JSONObject) o;
            W.trace = new JSONArray();
            JSONObject result = new JSONObject();
            try {
                result.put("result", step(op));
            } catch (RuntimeException e) {
                result.put("throws", failure(e));
            }
            result.put("trace", W.trace);
            results.add(result);
        }
        return results;
    }

    private static String failure(RuntimeException e) {
        if (e instanceof NullPointerException) return "Null";
        if (e instanceof ClassCastException) return "Cast";
        if (e instanceof IllegalStateException) return "State";
        return e.getClass().getName();
    }

    private static int number(JSONObject op, String key) { return ((Number) op.get(key)).intValue(); }
    private static Item item(JSONObject op, String key) {
        Object id = op.get(key);
        return id == null ? null : new Item(((Number) id).intValue());
    }

    /** The case's scenery: kept for the case once made, so a pulse sees what the handler changed. */
    private static Scenery scenery(JSONObject op) {
        int id = number(op, "id");
        if (scenery == null || scenery.getId() != id) {
            Object active = W.state.get("active");
            Object charge = W.state.get("charge");
            scenery = new Scenery(id, active == null || Boolean.TRUE.equals(active), charge == null ? 1000 : ((Number) charge).intValue());
        }
        return scenery;
    }

    @SuppressWarnings("unchecked")
    private static Object step(JSONObject op) throws Exception {
        String kind = (String) op.get("op");
        switch (kind) {
            case "registrations": {
                JSONArray all = new JSONArray();
                all.add(W.list("allowed", clay.getClass().getName(), W.ints(clay.allowedNodes)));
                for (W.Handler h : W.handlers)
                    all.add(W.list("addHandler", h.handler.getClass().getName(), h.id, h.type));
                for (W.Option o : W.options)
                    all.add(W.list("option", o.id, o.key, o.handler.getClass().getName()));
                all.add(W.list("destination", picking.getDestination(null, null) == null));
                for (W.Interaction i : W.interactions)
                    all.add(W.list("interaction", i.type, W.ints(i.ids), W.texts(i.options), i.persistent, i.distance, i.handler.getClass().getName()));
                for (W.Use u : W.uses)
                    all.add(W.list("useWith", u.type, W.ints(u.used), W.ints(u.with), u.handler.getClass().getName()));
                return all;
            }
            case "names": {
                JSONArray rows = new JSONArray();
                for (String[] row : core.cache.def.impl.ItemDefinition.NAMES) rows.add(W.list(Integer.parseInt(row[0]), row[1]));
                return rows;
            }
            case "set":
                W.state.putAll((JSONObject) new JSONParser().parse(((JSONObject) op.get("state")).toJSONString()));
                return null;
            case "clay":
                // SoftclayPlugin.handle with an event of the used item and the item it was used with.
                return clay.handle(new NodeUsageEvent(W.player, 0, item(op, "used"), item(op, "with")));
            case "create":
                if (W.handler == null) return "no handler";
                W.handler.create(number(op, "amount"), number(op, "index"));
                return null;
            case "getAll":
                if (W.handler == null) return "no handler";
                return W.handler.getAll(number(op, "index"));
            case "pulse": {
                if (W.pulse == null) return "no pulse";
                return W.pulse.pulse();
            }
            case "pick":
                // FieldPickingPlugin.handle, not the option's walk or dispatch.
                return picking.handle(W.player, scenery(op), (String) op.get("option"));
            case "interact": {
                W.Interaction i = W.interactions.get(number(op, "which"));
                return i.handler.invoke(W.player, scenery(op), 0);
            }
            case "use": {
                W.Use u = W.uses.get(number(op, "which"));
                return u.handler.invoke(W.player, new Item(number(op, "used")), scenery(op));
            }
            default:
                throw new IllegalArgumentException(kind);
        }
    }
}
