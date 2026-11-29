package oracle;

import content.global.skill.crafting.SnelmCraftPlugin;
import content.global.skill.crafting.lightsources.LanternCrafting;
import content.global.skill.crafting.lightsources.LightSourceExtinguisher;
import content.global.skill.crafting.lightsources.LightSourceLighter;
import content.global.skill.crafting.lightsources.LightSources;
import core.game.interaction.NodeUsageEvent;
import core.game.interaction.UseWithHandler;
import core.game.node.item.Item;
import java.io.BufferedReader;
import java.io.InputStreamReader;
import java.io.PrintStream;
import java.nio.charset.StandardCharsets;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;
import org.json.simple.parser.JSONParser;

/** Drives the unmodified light source and snelm crafting sources over the recording world, one JSON case per line. */
public final class Oracle {
    private static LanternCrafting lantern;
    private static LightSourceLighter lighter;
    private static LightSourceExtinguisher extinguisher;
    private static SnelmCraftPlugin snelm;

    public static void main(String[] args) throws Throwable {
        JSONParser parser = new JSONParser();
        lantern = new LanternCrafting();
        lantern.newInstance(null);
        lighter = new LightSourceLighter();
        lighter.newInstance(null);
        extinguisher = new LightSourceExtinguisher();
        extinguisher.newInstance(null);
        snelm = new SnelmCraftPlugin();
        snelm.newInstance(null);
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

    /** An item [id, amount, slot] of the operation, or null. */
    private static Item item(JSONObject op, String key) {
        JSONArray row = (JSONArray) op.get(key);
        if (row == null) return null;
        Item item = new Item(((Number) row.get(0)).intValue(), ((Number) row.get(1)).intValue());
        item.setSlot(((Number) row.get(2)).intValue());
        return item;
    }

    @SuppressWarnings("unchecked")
    private static JSONArray ints(int[] values) {
        JSONArray row = new JSONArray();
        for (int v : values) row.add(v);
        return row;
    }

    private static UseWithHandler plugin(String name) {
        switch (name) {
            case "lantern": return lantern;
            case "lighter": return lighter;
            default: return snelm;
        }
    }

    @SuppressWarnings("unchecked")
    private static Object step(JSONObject op) throws Exception {
        String kind = (String) op.get("op");
        switch (kind) {
            case "registrations": {
                JSONArray all = new JSONArray();
                for (UseWithHandler p : new UseWithHandler[] {lantern, lighter, snelm})
                    all.add(W.list("allowed", p.getClass().getName(), ints(p.allowedNodes)));
                for (W.Handler h : W.handlers)
                    all.add(W.list("addHandler", h.handler.getClass().getName(), h.id, h.type));
                for (W.Option o : W.options)
                    all.add(W.list("option", o.name, o.handler.getClass().getName()));
                return all;
            }
            case "tables": {
                JSONArray rows = new JSONArray();
                for (LightSources l : LightSources.values())
                    rows.add(W.list(l.name(), l.getEmptyID(), l.getFullID(), l.getLitID(), l.getLevelRequired(), l.getOpenFlame()));
                for (int id = 0; id < 10000; id++) {
                    LightSources l = LightSources.Companion.forId(id);
                    if (l != null) rows.add(W.list(id, l.name()));
                }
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
                // The plugin's handle with an event of the items named (or a null event), not UseWithHandler.run.
                if (Boolean.TRUE.equals(op.get("none"))) return plugin((String) op.get("plugin")).handle(null);
                return plugin((String) op.get("plugin")).handle(new NodeUsageEvent(W.player, 0, item(op, "used"), item(op, "with")));
            }
            case "extinguish":
                return extinguisher.handle(W.player, item(op, "node"), "extinguish");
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
