package oracle;

import content.global.skill.prayer.PrayerAltarListener;
import core.game.node.entity.player.Player;
import core.game.node.scenery.Scenery;
import java.io.BufferedReader;
import java.io.InputStreamReader;
import java.io.PrintStream;
import java.nio.charset.StandardCharsets;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;
import org.json.simple.parser.JSONParser;

/**
 * Drives the unmodified PrayerAltarListener over the recording world, one JSON case per line: `define` (the no-argument
 * constructor, then defineListeners), `interact` (the handler kept under the scenery id, SCENERY and the option
 * lowercased, invoked with the player and a scenery of the id; "none" when nothing is registered) and `queued` (the
 * script queueScript kept, invoked with stage 0; "none" when nothing is queued).
 */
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
    private static JSONArray run(JSONObject c) {
        W.state = (JSONObject) c.get("state");
        W.handlers.clear();
        W.queued = null;
        Player player = new Player();
        JSONArray results = new JSONArray();
        for (Object o : (JSONArray) c.get("ops")) {
            JSONObject op = (JSONObject) o;
            W.trace = new JSONArray();
            JSONObject result = new JSONObject();
            try {
                result.put("result", step(op, player));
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
        if (e instanceof IndexOutOfBoundsException) return "Index";
        if (e instanceof ClassCastException) return "Cast";
        return e.getClass().getName();
    }

    private static Object step(JSONObject op, Player player) {
        switch ((String) op.get("op")) {
            case "define":
                new PrayerAltarListener().defineListeners();
                return null;
            case "interact": {
                int id = ((Number) op.get("id")).intValue();
                String option = ((String) op.get("option")).toLowerCase();
                @SuppressWarnings("unchecked") kotlin.jvm.functions.Function2<Object, Object, Boolean> h = (kotlin.jvm.functions.Function2<Object, Object, Boolean>) W.handlers.get(id + ":1:" + option);
                if (h == null) return "none";
                return h.invoke(player, new Scenery(id));
            }
            case "queued": {
                if (W.queued == null) return "none";
                @SuppressWarnings("unchecked") kotlin.jvm.functions.Function1<Object, Object> q = (kotlin.jvm.functions.Function1<Object, Object>) W.queued;
                return q.invoke(0);
            }
            default:
                throw new IllegalStateException("unknown op " + op.get("op"));
        }
    }
}
