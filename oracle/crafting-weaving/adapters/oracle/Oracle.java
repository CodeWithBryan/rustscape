package oracle;

import content.global.skill.crafting.WeaveOptionPlugin;
import content.global.skill.crafting.WeaveOptionPlugin.WeavingItem;
import core.game.node.Node;
import core.game.node.item.Item;
import core.game.node.scenery.Scenery;
import java.io.BufferedReader;
import java.io.InputStreamReader;
import java.io.PrintStream;
import java.nio.charset.StandardCharsets;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;
import org.json.simple.parser.JSONParser;

/** Drives the unmodified weaving sources over the recording world, one JSON case per line. */
public final class Oracle {
    private static WeaveOptionPlugin plugin;

    public static void main(String[] args) throws Throwable {
        JSONParser parser = new JSONParser();
        plugin = new WeaveOptionPlugin();
        plugin.newInstance(null);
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
        if (e instanceof IndexOutOfBoundsException) return "Index";
        return e.getClass().getName();
    }

    private static int number(JSONObject op, String key) { return ((Number) op.get(key)).intValue(); }

    @SuppressWarnings("unchecked")
    private static Object step(JSONObject op) throws Exception {
        String kind = (String) op.get("op");
        switch (kind) {
            case "registrations": {
                JSONArray all = new JSONArray();
                for (W.Option o : W.options)
                    all.add(W.list("option", o.name, o.handler.getClass().getName()));
                all.add(W.list("destination", plugin.getDestination(null, null) == null));
                return all;
            }
            case "tables": {
                JSONArray rows = new JSONArray();
                for (WeavingItem w : WeavingItem.values())
                    rows.add(W.list(w.name(), w.getProduct().getId(), w.getProduct().getAmount(), w.getRequired().getId(),
                                    w.getRequired().getAmount(), w.getLevel(), W.bits(w.getExperience())));
                return rows;
            }
            case "names": {
                JSONArray rows = new JSONArray();
                for (String[] row : core.cache.def.impl.ItemDefinition.NAMES) rows.add(W.list(Integer.parseInt(row[0]), row[1]));
                return rows;
            }
            case "set":
                W.state.putAll((JSONObject) new JSONParser().parse(((JSONObject) op.get("state")).toJSONString()));
                return null;
            case "handle": {
                // WeaveOptionPlugin.handle with a scenery of the id, no node ("null") or an item ("item"), not the
                // option's walk or dispatch.
                Object node = op.get("node");
                Node target = node == null ? null : "item".equals(node) ? new Item(1759) : new Scenery(((Number) node).intValue());
                return plugin.handle(W.player, target, "weave");
            }
            case "create":
                if (W.handler == null) return "no handler";
                W.handler.create(number(op, "amount"), number(op, "index"));
                return null;
            case "getAll":
                if (W.handler == null) return "no handler";
                return W.handler.getAll(number(op, "index"));
            case "pulse": {
                // pulse() of the pulse the last run kept: its answer, its delay and whether it is running.
                if (W.pulse == null) return "no pulse";
                boolean done = W.pulse.pulse();
                return W.list(done, W.pulse.getDelay(), W.pulse.isRunning());
            }
            case "stop": {
                if (W.pulse == null) return "no pulse";
                W.pulse.stop();
                return W.pulse.isRunning();
            }
            default:
                throw new IllegalArgumentException(kind);
        }
    }
}
