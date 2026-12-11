package oracle;

import content.global.handlers.scenery.ThievingGuidePlugin;
import core.game.node.entity.player.Player;
import core.game.node.scenery.Scenery;
import core.game.system.task.Pulse;
import java.io.BufferedReader;
import java.io.InputStreamReader;
import java.io.PrintStream;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.List;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;
import org.json.simple.parser.JSONParser;

/** Drives the unmodified ThievingGuidePlugin over the recording world, one JSON case per line. */
public final class Oracle {
    private static final Player PLAYER = new Player();

    public static void main(String[] args) throws Throwable {
        JSONParser parser = new JSONParser();
        W.trace = new JSONArray();
        new ThievingGuidePlugin().newInstance(null);
        // A pulse body that throws is printed by Pulse.update; the log is not part of the corpus.
        System.setErr(new PrintStream(java.io.OutputStream.nullOutputStream()));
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
        // A copy: "set" changes the world, never the case as written out.
        W.reset(new JSONObject((JSONObject) c.get("state")));
        // Collections.shuffle(List)'s private generator, seeded per case.
        java.lang.reflect.Field shuffle = java.util.Collections.class.getDeclaredField("r");
        shuffle.setAccessible(true);
        shuffle.set(null, new java.util.Random(W.number("shuffleSeed")));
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
        if (e instanceof IndexOutOfBoundsException) return "Index";
        if (e instanceof ClassCastException) return "Cast";
        return e.getClass().getName();
    }

    @SuppressWarnings("unchecked")
    private static Object step(JSONObject op) {
        String kind = (String) op.get("op");
        switch (kind) {
            case "registrations":
                return W.registrations;
            case "set":
                W.state.putAll((JSONObject) op.get("state"));
                return null;
            case "handle":
                // The registered plugin, with a scenery of the id the case names.
                return W.handler.handle(PLAYER, new Scenery(((Number) op.get("node")).intValue()), (String) op.get("option"));
            case "tick": {
                // One world tick: every pending pulse's update, in submission order; a pulse submitted during the
                // tick runs from the next one.
                JSONArray done = new JSONArray();
                List<Pulse> pending = new ArrayList<>(W.pulses);
                for (Pulse pulse : pending) {
                    boolean finished = pulse.update();
                    done.add(finished);
                    if (finished) W.pulses.remove(pulse);
                }
                return done;
            }
            default:
                throw new IllegalArgumentException(kind);
        }
    }
}
