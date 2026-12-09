package oracle;

import content.global.handlers.item.withitem.GraniteSplittingPlugin;
import content.global.skill.gather.PickaxeRepairPlugin;
import core.game.interaction.NodeUsageEvent;
import core.game.interaction.UseWithHandler;
import core.game.node.entity.player.Player;
import core.game.node.item.Item;
import java.io.BufferedReader;
import java.io.InputStreamReader;
import java.io.PrintStream;
import java.nio.charset.StandardCharsets;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;
import org.json.simple.parser.JSONParser;

/** Drives the unmodified skill-side item handlers over the recording world, one JSON case per line. */
public final class Oracle {
    private static final Player PLAYER = new Player();
    private static final java.util.Map<String, UseWithHandler> PLUGINS = new java.util.LinkedHashMap<>();
    private static final JSONArray REGISTERED = new JSONArray();

    @SuppressWarnings("unchecked")
    public static void main(String[] args) throws Throwable {
        JSONParser parser = new JSONParser();
        PLUGINS.put("pickaxe", new PickaxeRepairPlugin());
        PLUGINS.put("granite", new GraniteSplittingPlugin());
        for (java.util.Map.Entry<String, UseWithHandler> e : PLUGINS.entrySet()) {
            W.trace = new JSONArray();
            Object instance = e.getValue().newInstance(null);
            JSONArray row = new JSONArray();
            row.add(e.getKey());
            row.add(instance == e.getValue());
            row.add(ints(e.getValue().allowedNodes));
            row.add(W.trace);
            REGISTERED.add(row);
        }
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
        return e.getClass().getName();
    }

    private static int number(JSONObject op, String key) { return ((Number) op.get(key)).intValue(); }

    @SuppressWarnings("unchecked")
    private static JSONArray ints(int[] values) {
        JSONArray row = new JSONArray();
        for (int v : values) row.add(v);
        return row;
    }

    @SuppressWarnings("unchecked")
    private static Object step(JSONObject op) throws Exception {
        String kind = (String) op.get("op");
        switch (kind) {
            case "registrations":
                return REGISTERED;
            case "handle": {
                // UseWithHandler.handle of the named plugin with an event of two items, not UseWithHandler.run.
                UseWithHandler plugin = PLUGINS.get((String) op.get("plugin"));
                Item used = new Item(number(op, "used"), op.containsKey("amount") ? number(op, "amount") : 1);
                return plugin.handle(new NodeUsageEvent(PLAYER, 0, used, new Item(number(op, "with"))));
            }
            default:
                throw new IllegalArgumentException(kind);
        }
    }
}
