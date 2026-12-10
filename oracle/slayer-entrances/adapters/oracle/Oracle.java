package oracle;

import core.game.interaction.OptionHandler;
import core.game.node.entity.player.Player;
import core.game.node.scenery.Scenery;
import core.game.world.map.Location;
import java.io.BufferedReader;
import java.io.InputStreamReader;
import java.io.PrintStream;
import java.nio.charset.StandardCharsets;
import java.util.HashMap;
import java.util.Map;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;
import org.json.simple.parser.JSONParser;

/** Drives SlayerTowerPlugin and SlayerPlugin over the recording world, one JSON case per line. */
public final class Oracle {
    private static final Player PLAYER = new Player();
    private static final Map<String, OptionHandler> HANDLERS = new HashMap<>();

    public static void main(String[] args) throws Throwable {
        JSONParser parser = new JSONParser();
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
    private static JSONArray run(JSONObject c) throws Throwable {
        // A copy: the replacements write to the world, the case keeps its declared state.
        W.state = (JSONObject) new JSONParser().parse(((JSONObject) c.get("state")).toJSONString());
        JSONArray results = new JSONArray();
        for (Object o : (JSONArray) c.get("ops")) {
            JSONObject op = (JSONObject) o;
            W.trace = new JSONArray();
            JSONObject result = new JSONObject();
            try {
                result.put("result", step(op));
            } catch (RuntimeException e) {
                result.put("throws", e instanceof NullPointerException ? "Null" : e.getClass().getName());
            }
            result.put("trace", W.trace);
            results.add(result);
        }
        return results;
    }

    private static Scenery scenery(JSONObject op) {
        JSONArray at = (JSONArray) op.get("at");
        Location location = Location.create(((Number) at.get(0)).intValue(), ((Number) at.get(1)).intValue(), ((Number) at.get(2)).intValue());
        return new Scenery(((Number) op.get("node")).intValue(), location);
    }

    private static Object step(JSONObject op) throws Throwable {
        String kind = (String) op.get("op");
        switch (kind) {
            case "register": {
                // ClassScanner: the no-argument constructor, then newInstance(null).
                W.registrations = new JSONArray();
                W.digs.clear();
                OptionHandler plugin = (OptionHandler) Class.forName((String) op.get("class")).getDeclaredConstructor().newInstance();
                plugin.newInstance(null);
                HANDLERS.put((String) op.get("class"), plugin);
                return W.registrations;
            }
            case "handle":
                return HANDLERS.get((String) op.get("class")).handle(PLAYER, scenery(op), (String) op.get("option"));
            case "destination": {
                Location at = HANDLERS.get((String) op.get("class")).getDestination(PLAYER, scenery(op));
                return at == null ? null : W.tile(at);
            }
            case "dig":
                W.digs.get(((Number) op.get("index")).intValue()).run(PLAYER);
                return null;
            default:
                throw new IllegalArgumentException(kind);
        }
    }
}
