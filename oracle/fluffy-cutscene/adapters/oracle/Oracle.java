package oracle;

import content.global.skill.summoning.SummoningTrainingRoom.FluffyCutscene;
import content.global.skill.summoning.SummoningTrainingRoom.FluffyCutscene.FluffyDialogue;
import core.game.activity.CutscenePlugin;
import core.game.node.entity.player.Player;
import core.game.world.map.Location;
import java.io.BufferedReader;
import java.io.InputStreamReader;
import java.io.PrintStream;
import java.nio.charset.StandardCharsets;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;
import org.json.simple.parser.JSONParser;

/** Drives the unmodified FluffyCutscene and FluffyDialogue over the recording world, one JSON case per line. */
public final class Oracle {
    private static FluffyCutscene proto;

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
        W.state = (JSONObject) new JSONParser().parse(((JSONObject) c.get("state")).toJSONString());
        W.player = new Player();
        W.familiar = new content.global.skill.summoning.familiar.Familiar();
        W.pulses.clear();
        W.current = null;
        W.cutscene = null;
        W.dialogue = null;
        proto = null;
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
            result.put("stage", W.dialogue == null ? null : W.dialogue.oracleStage());
            result.put("current", W.label(W.current));
            results.add(result);
        }
        return results;
    }

    private static String failure(RuntimeException e) {
        if (e instanceof NullPointerException) return "Null";
        if (e instanceof ClassCastException) return "Cast";
        if (e instanceof ArrayIndexOutOfBoundsException) return "Index";
        return e.getClass().getName();
    }

    private static int number(JSONObject op, String key) { return ((Number) op.get(key)).intValue(); }

    private static Object loc(Location l) { return l == null ? null : W.list(l.getX(), l.getY(), l.getZ()); }

    /** The case's "base" given to the cutscene instance (null when absent). */
    private static void base() {
        if (W.cutscene == null) return;
        JSONArray b = (JSONArray) W.state.get("base");
        W.cutscene.oracleBase(b == null ? null
            : new Location(((Number) b.get(0)).intValue(), ((Number) b.get(1)).intValue(), ((Number) b.get(2)).intValue()));
    }

    @SuppressWarnings("unchecked")
    private static Object step(JSONObject op) throws Throwable {
        String kind = (String) op.get("op");
        switch (kind) {
            case "proto":
                proto = new FluffyCutscene();
                return W.list(proto.getName(), proto.getClass().getName());
            case "register":
                proto.register();
                return null;
            case "instance":
                W.cutscene = (CutscenePlugin) proto.newInstance(W.player);
                base();
                return W.list(W.cutscene.getName(), W.cutscene.getClass().getName());
            case "configure":
                W.cutscene.configure();
                return W.cutscene.oracleRegion() == null ? null : W.cutscene.oracleRegion().getId();
            case "open":
                W.cutscene.open();
                return null;
            case "end":
                W.cutscene.end();
                return null;
            case "spawn":
                return loc(W.cutscene.getSpawnLocation());
            case "startLoc":
                return loc(W.cutscene.getStartLocation());
            case "dialogue": {
                W.dialogue = new FluffyDialogue().newInstance(W.player);
                JSONArray ids = new JSONArray();
                for (int id : W.dialogue.getIds()) ids.add(id);
                return ids;
            }
            case "current":
                W.current = Boolean.TRUE.equals(op.get("set")) ? W.dialogue : null;
                return null;
            case "dOpen": {
                String arg = (String) op.get("arg");
                if ("none".equals(arg)) return W.dialogue.open();
                return W.dialogue.open("other".equals(arg) ? "other" : W.cutscene);
            }
            case "handle":
                return W.dialogue.handle(0, 0);
            case "stage":
                W.dialogue.setStage(number(op, "stage"));
                return null;
            case "pulse": {
                int n = number(op, "n");
                if (n >= W.pulses.size()) return "no pulse";
                return W.pulses.get(n).pulse();
            }
            case "dEnd":
                W.dialogue.end();
                return null;
            case "set":
                W.state.putAll((JSONObject) new JSONParser().parse(((JSONObject) op.get("state")).toJSONString()));
                if (((JSONObject) op.get("state")).containsKey("base")) base();
                return null;
            default:
                throw new IllegalArgumentException(kind);
        }
    }
}
