package oracle;

import content.global.skill.magic.SpellListeners;
import content.global.skill.magic.modern.ModernListeners;
import core.game.node.Node;
import core.game.node.entity.player.Player;
import core.game.node.item.Item;
import core.game.node.scenery.Scenery;
import core.game.world.map.Location;
import java.io.BufferedReader;
import java.io.InputStreamReader;
import java.io.PrintStream;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.Collections;
import java.util.List;
import java.util.Map;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;
import org.json.simple.parser.JSONParser;

/** Drives the unchanged spell listener sources over the recording world, one JSON case per line. */
public final class Oracle {
    private static final Player PLAYER = new Player();

    public static void main(String[] args) throws Throwable {
        JSONParser parser = new JSONParser();
        new ModernListeners().defineListeners();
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
    private static JSONArray run(JSONObject c) {
        W.state = (JSONObject) copy(c.get("state"));
        W.movement = null;
        W.script = null;
        W.create = null;
        W.maxAmount = null;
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
            result.put("inv", copy(W.state.get("inv")));
            result.put("attr", copy(W.state.get("attr")));
            results.add(result);
        }
        return results;
    }

    private static String failure(RuntimeException e) {
        if (e instanceof NullPointerException) return "Null";
        if (e instanceof IndexOutOfBoundsException) return "Index";
        if (e instanceof ClassCastException) return "Cast";
        return e.getClass().getName();
    }

    /** The node a run names: none, an inventory slot's item, or a scenery at a tile. */
    private static Node node(Object spec) {
        if (spec == null) return null;
        JSONObject n = (JSONObject) spec;
        switch ((String) n.get("kind")) {
            case "item": {
                int slot = ((Number) n.get("slot")).intValue();
                JSONArray s = W.slot(slot);
                return new Item(((Number) s.get(0)).intValue(), ((Number) s.get(1)).intValue(), slot);
            }
            case "scenery":
                return new Scenery(((Number) n.get("id")).intValue(), Location.of(n.get("at")));
            default:
                throw new IllegalArgumentException((String) n.get("kind"));
        }
    }

    @SuppressWarnings("unchecked")
    private static Object step(JSONObject op) {
        String kind = (String) op.get("op");
        switch (kind) {
            case "listeners": {
                // Every registered key and its range, sorted.
                List<String> keys = new ArrayList<>();
                for (Map.Entry<String, Integer> e : SpellListeners.INSTANCE.getSpellRanges().entrySet()) keys.add(e.getKey() + "=" + e.getValue());
                Collections.sort(keys);
                JSONArray all = new JSONArray();
                all.addAll(keys);
                return all;
            }
            case "set":
                W.state.putAll((JSONObject) copy(op.get("state")));
                return null;
            case "run":
                SpellListeners.run(((Number) op.get("button")).intValue(), ((Number) op.get("type")).intValue(), (String) op.get("book"), PLAYER, node(op.get("node")));
                return null;
            case "update":
                return W.movement.update();
            case "script":
                return W.script.invoke(((Number) op.get("stage")).intValue());
            case "maxAmount":
                return W.maxAmount.invoke(((Number) op.get("item")).intValue());
            case "create":
                W.create.invoke(((Number) op.get("item")).intValue(), ((Number) op.get("amount")).intValue());
                return null;
            default:
                throw new IllegalArgumentException(kind);
        }
    }

    /** A deep copy through the JSON text, so a case never shares state. */
    private static Object copy(Object value) {
        try {
            return new JSONParser().parse(JSONObject.toJSONString(Collections.singletonMap("v", value)).replaceFirst("^\\{\"v\":", "").replaceFirst("\\}$", ""));
        } catch (org.json.simple.parser.ParseException e) {
            throw new IllegalStateException(e);
        }
    }
}
