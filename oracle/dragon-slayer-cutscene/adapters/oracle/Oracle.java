package oracle;

import content.region.misthalin.varrock.quest.dragonslayer.DragonSlayerCutscene;
import content.region.misthalin.varrock.quest.dragonslayer.DragonSlayerCutscene.DSNedDialogue;
import core.game.activity.CutscenePlugin;
import core.game.node.entity.npc.NPC;
import core.game.node.entity.player.Player;
import core.game.system.task.Pulse;
import core.game.world.map.Location;
import core.net.packet.context.CameraContext;
import java.io.BufferedReader;
import java.io.InputStreamReader;
import java.io.PrintStream;
import java.nio.charset.StandardCharsets;
import java.util.List;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;
import org.json.simple.parser.JSONParser;

/** Drives the unmodified DragonSlayerCutscene and DSNedDialogue over the recording world, one JSON case per line. */
public final class Oracle {
    private static DragonSlayerCutscene proto;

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
        W.pulses.clear();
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
            result.put("view", view());
            results.add(result);
        }
        return results;
    }

    /** The sources' own state after the operation: the bobbing pulse's and the dialogue's fields. */
    @SuppressWarnings("unchecked")
    private static JSONObject view() {
        JSONObject v = new JSONObject();
        if (W.cutscene instanceof DragonSlayerCutscene) {
            DragonSlayerCutscene.BobingPulse bob = ((DragonSlayerCutscene) W.cutscene).getBobinPulse();
            v.put("bob", W.list(bob.isRunning(), W.field(bob, "alternate"), W.field(bob, "counter"),
                camera((CameraContext) W.field(bob, "position")), camera((CameraContext) W.field(bob, "rotation"))));
            JSONArray npcs = new JSONArray();
            for (NPC n : W.cutscene.getNPCS()) npcs.add(W.label(n));
            v.put("npcs", npcs);
        }
        if (W.dialogue != null) {
            JSONArray fires = new JSONArray();
            for (Location l : (List<Location>) W.field(W.dialogue, "fires")) fires.add(W.label(l));
            v.put("fires", fires);
            v.put("finished", W.field(W.dialogue, "finished"));
            v.put("quest", W.field(W.dialogue, "quest") != null);
            v.put("cutscene", W.label(W.field(W.dialogue, "cutscene")));
            v.put("npc", W.label(W.dialogue.oracleNpc()));
        }
        return v;
    }

    private static Object camera(CameraContext c) {
        return c == null ? null : W.list(c.type.name(), c.x, c.y, c.height, c.speed, c.zoomSpeed);
    }

    private static String failure(RuntimeException e) {
        if (e instanceof NullPointerException) return "Null";
        if (e instanceof ClassCastException) return "Cast";
        if (e instanceof ArrayIndexOutOfBoundsException || e instanceof IndexOutOfBoundsException) return "Index";
        return e.getClass().getName();
    }

    private static int number(JSONObject op, String key) { return ((Number) op.get(key)).intValue(); }

    private static Object loc(Location l) { return l == null ? null : W.list(l.getX(), l.getY(), l.getZ()); }

    private static Location location(JSONArray a) {
        return new Location(((Number) a.get(0)).intValue(), ((Number) a.get(1)).intValue(), ((Number) a.get(2)).intValue());
    }

    /** The case's "base" given to the cutscene instance (null when absent). */
    private static void base() {
        if (W.cutscene == null) return;
        JSONArray b = (JSONArray) W.state.get("base");
        W.cutscene.oracleBase(b == null ? null : location(b));
    }

    /** The NPC an open passes: the cutscene's first NPC, or one made where the case says ("ned"). */
    private static NPC ned() {
        if (W.cutscene != null && !W.cutscene.getNPCS().isEmpty()) return W.cutscene.getNPCS().get(0);
        return new NPC(918, location((JSONArray) W.state.get("ned")));
    }

    @SuppressWarnings("unchecked")
    private static Object step(JSONObject op) throws Throwable {
        String kind = (String) op.get("op");
        switch (kind) {
            case "proto":
                proto = new DragonSlayerCutscene();
                return W.list(proto.getName(), proto.getClass().getName(), proto.isFade());
            case "register":
                proto.register();
                return null;
            case "instance":
                W.cutscene = (CutscenePlugin) proto.newInstance(W.player);
                base();
                return W.list(W.cutscene.getName(), W.cutscene.getClass().getName(), W.label(W.cutscene.oraclePlayer()));
            case "configure":
                W.cutscene.configure();
                return W.cutscene.oracleRegion() == null ? null : W.cutscene.oracleRegion().getId();
            case "start":
                return W.cutscene.start(W.player, Boolean.TRUE.equals(op.get("login")));
            case "startPulse": {
                Pulse p = W.cutscene.getStartPulse();
                W.emit("startPulse", p.getClass().getName(), p.getDelay(), W.checks(p), W.pulses.size());
                W.pulses.add(p);
                return null;
            }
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
                W.dialogue = new DSNedDialogue().newInstance(W.player);
                JSONArray ids = new JSONArray();
                for (int id : W.dialogue.getIds()) ids.add(id);
                return ids;
            }
            case "dOpen": {
                String arg = (String) op.get("arg");
                switch (arg) {
                    case "none": return W.dialogue.open();
                    case "other": return W.dialogue.open("other");
                    case "npc": return W.dialogue.open(ned());
                    case "npcOther": return W.dialogue.open(ned(), "other");
                    default: return W.dialogue.open(ned(), W.cutscene);
                }
            }
            case "handle":
                return W.dialogue.handle(0, op.containsKey("button") ? number(op, "button") : 0);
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
