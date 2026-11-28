package oracle;

import content.global.skill.crafting.PotteryPlugin;
import content.global.skill.crafting.pottery.PotteryItem;
import core.game.interaction.NodeUsageEvent;
import core.game.interaction.OptionHandler;
import core.game.interaction.UseWithHandler;
import core.game.node.item.Item;
import java.io.BufferedReader;
import java.io.InputStreamReader;
import java.io.PrintStream;
import java.nio.charset.StandardCharsets;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;
import org.json.simple.parser.JSONParser;

/** Drives the unmodified pottery sources over the recording world, one JSON case per line. */
public final class Oracle {
    private static PotteryPlugin plugin;
    /** The FireOvenPlugin and the FireUseHandler the plugin's newInstance made, as they registered themselves. */
    private static OptionHandler oven;
    private static UseWithHandler fireUse;

    public static void main(String[] args) throws Throwable {
        JSONParser parser = new JSONParser();
        plugin = new PotteryPlugin();
        plugin.newInstance(null);
        oven = (OptionHandler) W.options.get(0).handler;
        for (W.Handler h : W.handlers) if (h.handler != plugin) fireUse = h.handler;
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
        W.player.attributes.clear();
        if (W.flag("spun")) W.player.attributes.put("diary:varrock:spun-bowl", true);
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
    private static JSONArray ints(int[] values) {
        JSONArray row = new JSONArray();
        for (int v : values) row.add(v);
        return row;
    }

    /** An event of the used item (none for a null id) and no node used with: no handler here reads the latter. */
    private static NodeUsageEvent event(JSONObject op) {
        Object used = op.get("used");
        return new NodeUsageEvent(W.player, 0, used == null ? null : new Item(((Number) used).intValue()), null);
    }

    @SuppressWarnings("unchecked")
    private static Object step(JSONObject op) throws Exception {
        String kind = (String) op.get("op");
        switch (kind) {
            case "registrations": {
                JSONArray all = new JSONArray();
                all.add(W.list("allowed", plugin.getClass().getName(), ints(plugin.allowedNodes)));
                all.add(W.list("allowed", fireUse.getClass().getName(), ints(fireUse.allowedNodes)));
                for (W.Option o : W.options)
                    all.add(W.list("option", o.id, o.key, o.handler.getClass().getName()));
                for (W.Handler h : W.handlers)
                    all.add(W.list("addHandler", h.handler.getClass().getName(), h.id, h.type));
                all.add(W.list("destination", oven.getDestination(null, null) == null));
                return all;
            }
            case "tables": {
                JSONArray rows = new JSONArray();
                for (PotteryItem p : PotteryItem.values())
                    rows.add(W.list(p.name(), p.getUnfinished().getId(), p.getUnfinished().getAmount(), p.getProduct().getId(),
                                    p.getProduct().getAmount(), p.getLevel(), W.bits(p.getExp()), W.bits(p.getFireExp()),
                                    PotteryItem.forId(p.getUnfinished().getId()).name(), PotteryItem.forId(p.getProduct().getId()) == null));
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
            case "wheel":
                // PotteryPlugin.handle with an event of the used item, not UseWithHandler.run.
                return plugin.handle(event(op));
            case "fire":
                // FireOvenPlugin.handle, not the option's walk or dispatch.
                return oven.handle(W.player, null, "fire");
            case "use":
                return fireUse.handle(event(op));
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
