package oracle;

import core.game.interaction.InteractionListener;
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

/** Drives the guild doors' original source over the recording world, one JSON case per line. */
public final class Oracle {
    private static final Player PLAYER = new Player();
    /** Each OptionHandler class's registered plugin, by class name. */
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
        W.state = (JSONObject) c.get("state");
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

    private static Scenery scenery(JSONObject op) {
        JSONArray at = (JSONArray) op.get("at");
        Location location = Location.create(((Number) at.get(0)).intValue(), ((Number) at.get(1)).intValue(), ((Number) at.get(2)).intValue());
        return new Scenery(((Number) op.get("node")).intValue(), location);
    }

    private static Object step(JSONObject op) throws Throwable {
        String kind = (String) op.get("op");
        switch (kind) {
            case "register": {
                // ClassScanner: the no-argument constructor, then newInstance(null) or defineListeners().
                W.registrations = new JSONArray();
                W.listeners.clear();
                Object plugin = Class.forName((String) op.get("class")).getDeclaredConstructor().newInstance();
                if (plugin instanceof InteractionListener) {
                    ((InteractionListener) plugin).defineListeners();
                } else {
                    ((OptionHandler) plugin).newInstance(null);
                    HANDLERS.put((String) op.get("class"), W.handler);
                }
                return W.registrations;
            }
            case "set":
                W.state.putAll((JSONObject) op.get("state"));
                return null;
            case "handle":
                // The class's registered plugin, with a scenery of the id and tile the operation names.
                return HANDLERS.get((String) op.get("class")).handle(PLAYER, scenery(op), (String) op.get("option"));
            case "listener":
                // ChampionsGuildDoor's registered handler, with the scenery the operation names.
                return W.listeners.get(0).invoke(PLAYER, scenery(op));
            case "destination": {
                Location at = HANDLERS.get((String) op.get("class")).getDestination(PLAYER, scenery(op));
                return at == null ? null : W.tile(at);
            }
            default:
                throw new IllegalArgumentException(kind);
        }
    }
}
