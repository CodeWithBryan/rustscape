package oracle;

import content.region.desert.handlers.DesertZone;
import core.game.node.entity.player.Player;
import core.game.system.task.Pulse;
import java.io.BufferedReader;
import java.io.InputStreamReader;
import java.io.PrintStream;
import java.lang.reflect.Field;
import java.nio.charset.StandardCharsets;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;
import org.json.simple.parser.JSONParser;

/** Drives DesertZone over the recording world, one JSON case per line. */
public final class Oracle {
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
    private static Object field(String name) throws Throwable {
        Field f = DesertZone.class.getDeclaredField(name);
        f.setAccessible(true);
        return f.get(null);
    }

    @SuppressWarnings("unchecked")
    private static JSONArray run(JSONObject c) throws Throwable {
        W.state = (JSONObject) new JSONParser().parse(((JSONObject) c.get("state")).toJSONString());
        W.ticks = ((Number) W.state.get("ticks")).intValue();
        // The statics of a fresh class load: no players, the pulse never run.
        ((List<?>) field("PLAYERS")).clear();
        Pulse pulse = (Pulse) field("pulse");
        pulse.reset();
        Map<String, Player> players = new HashMap<>();
        DesertZone zone = null;
        JSONArray results = new JSONArray();
        for (Object o : (JSONArray) c.get("ops")) {
            JSONObject op = (JSONObject) o;
            W.trace = new JSONArray();
            JSONObject result = new JSONObject();
            try {
                String kind = (String) op.get("op");
                Object value = null;
                switch (kind) {
                    case "register":
                        // ClassScanner: the no-argument constructor, then newInstance(null).
                        zone = new DesertZone();
                        zone.newInstance(null);
                        break;
                    case "evaporate":
                        DesertZone.evaporate(player(players, (String) op.get("player")));
                        break;
                    case "drink":
                        value = DesertZone.drink(player(players, (String) op.get("player")));
                        break;
                    case "enter":
                        value = zone.enter(player(players, (String) op.get("player")));
                        break;
                    case "leave":
                        value = zone.leave(player(players, (String) op.get("player")), (Boolean) op.get("logout"));
                        break;
                    case "pulse":
                        // The pulser's call of the submitted pulse (its delay is the Pulse class's).
                        value = pulse.pulse();
                        if ((Boolean) value) pulse.stop();
                        break;
                    case "ticks":
                        W.ticks = ((Number) op.get("value")).intValue();
                        break;
                    case "set":
                        // A copy: the declared value is recorded with the op, and the player's
                        // map is mutated by the operations that follow.
                        W.player((String) op.get("player")).put(op.get("key"),
                                org.json.simple.JSONValue.parse(org.json.simple.JSONValue.toJSONString(op.get("value"))));
                        break;
                    default:
                        throw new IllegalArgumentException(kind);
                }
                result.put("result", value);
                result.put("running", pulse.isRunning());
                result.put("players", names(field("PLAYERS")));
            } catch (RuntimeException e) {
                result.put("throws", e instanceof NullPointerException ? "Null" : e.getClass().getName());
            }
            result.put("trace", W.trace);
            results.add(result);
        }
        return results;
    }

    private static Player player(Map<String, Player> players, String name) {
        return players.computeIfAbsent(name, Player::new);
    }

    @SuppressWarnings("unchecked")
    private static JSONArray names(Object list) {
        JSONArray out = new JSONArray();
        for (Object p : (List<?>) list) out.add(((Player) p).name);
        return out;
    }
}
