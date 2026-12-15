package oracle;

import content.minigame.allfiredup.AFUBeacon;
import content.minigame.allfiredup.AFUBeaconListeners;
import content.minigame.allfiredup.AFURepairClimbHandler;
import content.minigame.allfiredup.AFUTimer;
import content.minigame.allfiredup.BeaconTenderDialogue;
import content.region.misthalin.varrock.dialogue.KingRoaldDialogue;
import core.game.dialogue.DialogueFile;
import core.game.dialogue.DialoguePlugin;
import core.game.node.entity.npc.NPC;
import core.game.node.entity.player.Player;
import core.game.node.scenery.Scenery;
import core.game.world.map.Location;
import java.io.BufferedReader;
import java.io.InputStreamReader;
import java.io.PrintStream;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.List;
import java.util.Map;
import java.util.TreeMap;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;
import org.json.simple.parser.JSONParser;

/**
 * Drives the unmodified All Fired Up classes over the recording world, one JSON case per line.
 *
 * Operations: `boot` (the scan: AFUBeaconListeners and AFURepairClimbHandler's defineListeners, then the dialogue
 * plugins BeaconTenderDialogue and KingRoaldDialogue registered by id), `interact` (the `on` handler for the id, or the
 * type-wide one, under the option with a player and a Scenery at `at`), `script` (the player's queued script at a
 * stage), `talk` (DialogueInterpreter.open(npc id, new NPC(id))), `handle` (DialogueInterpreter.handle(component,
 * button) as the interpreter routes it: the END_DIALOGUE close, then the plugin's file or the plugin with button - 1),
 * `timerRun`, `timerAdd`, `timerParse`, `timer` (the player's AFUTimer: run, addTime, parse and a snapshot through
 * save, getLitBeacons and getBonusExperience), `beacon` (AFUBeacon.forLocation and getState), `repaired`
 * (AFURepairClimbHandler.isRepaired) and `player` (the player's varbits, attributes, quest stages and inventory).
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
    private static JSONArray run(JSONObject c) throws Exception {
        JSONObject s = (JSONObject) c.get("state");
        W.reset(s);
        List<Player> players = new ArrayList<>();
        for (Object p : (JSONArray) s.get("players")) players.add(new Player((JSONObject) p));
        JSONArray results = new JSONArray();
        for (Object o : (JSONArray) c.get("ops")) {
            JSONObject op = (JSONObject) o;
            W.trace = new JSONArray();
            JSONObject result = new JSONObject();
            try {
                result.put("result", step(op, players));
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
        return e.getClass().getName() + ": " + e.getMessage();
    }

    private static int i(JSONObject op, String key) { return ((Number) op.get(key)).intValue(); }
    private static Location loc(Object o) {
        JSONArray a = (JSONArray) o;
        return new Location(((Number) a.get(0)).intValue(), ((Number) a.get(1)).intValue(), ((Number) a.get(2)).intValue());
    }
    private static Player who(JSONObject op, List<Player> players) {
        return players.get(op.get("player") == null ? 0 : i(op, "player"));
    }
    private static void register(DialoguePlugin d) {
        for (int id : d.getIds()) W.dialogues.put(id, d);
    }

    @SuppressWarnings("unchecked")
    private static JSONObject timer(AFUTimer t, Player p) {
        JSONObject o = new JSONObject();
        JSONObject root = new JSONObject();
        t.save(root, p);
        o.put("beacons", root.get("beacons"));
        o.put("lit", t.getLitBeacons());
        o.put("bonus", W.bits(t.getBonusExperience()));
        return o;
    }

    @SuppressWarnings("unchecked")
    private static JSONObject snapshot(Player p) {
        JSONObject o = new JSONObject();
        JSONObject v = new JSONObject();
        for (Map.Entry<Integer, Integer> e : new TreeMap<>(p.varbits).entrySet()) v.put(e.getKey().toString(), e.getValue());
        o.put("varbits", v);
        JSONObject a = new JSONObject();
        for (Map.Entry<String, Object> e : new TreeMap<>(p.attributes).entrySet()) a.put(e.getKey(), e.getValue());
        o.put("attributes", a);
        JSONObject q = new JSONObject();
        for (Map.Entry<Integer, Integer> e : new TreeMap<>(p.quests).entrySet()) q.put(e.getKey().toString(), e.getValue());
        o.put("quests", q);
        JSONObject h = new JSONObject();
        for (Map.Entry<Integer, Integer> e : new TreeMap<>(p.held).entrySet()) if (e.getValue() != 0) h.put(e.getKey().toString(), e.getValue());
        o.put("inventory", h);
        o.put("timer", p.timers.containsKey(AFUTimer.class));
        o.put("dialogue", p.getDialogueInterpreter().current == null ? null : p.getDialogueInterpreter().current.getClass().getSimpleName());
        return o;
    }

    @SuppressWarnings("unchecked")
    private static Object step(JSONObject op, List<Player> players) throws Exception {
        switch ((String) op.get("op")) {
            case "boot":
                // scan.contentInterfaces: the two listeners; scan.initializable: BeaconTenderDialogue; KingRoaldDialogue
                // is defined by ShieldofArrav's newInstance (ClassScanner.definePlugins).
                new AFUBeaconListeners().defineListeners();
                new AFURepairClimbHandler().defineListeners();
                register(new BeaconTenderDialogue(null));
                register(new KingRoaldDialogue(null));
                return null;
            case "interact": {
                String type = (String) op.get("type");
                String option = ((String) op.get("option")).toLowerCase();
                Object h = W.handlers.get("on:" + i(op, "id") + ":" + type + ":" + option);
                if (h == null) h = W.handlers.get("on:*:" + type + ":" + option);
                if (h == null) return "none";
                Scenery node = new Scenery(i(op, "id"), loc(op.get("at")));
                return ((kotlin.jvm.functions.Function2<Object, Object, Boolean>) h).invoke(who(op, players), node);
            }
            case "script": {
                Player p = who(op, players);
                if (p.script == null) return "none";
                kotlin.jvm.functions.Function1<Integer, Boolean> script = p.script;
                boolean done = script.invoke(i(op, "stage"));
                if (done && p.script == script) p.script = null;
                return done;
            }
            case "talk": {
                Player p = who(op, players);
                int id = i(op, "npc");
                return p.getDialogueInterpreter().open(id, new NPC(id));
            }
            case "handle": {
                Player p = who(op, players);
                DialoguePlugin d = p.getDialogueInterpreter().current;
                if (d == null) return "none";
                int end = core.tools.DialogueConstKt.END_DIALOGUE;
                if ((d.file != null && d.file.getCurrentStage() == end) || d.stage == end) {
                    W.emit("endClose", p.name);
                    p.getDialogueInterpreter().close();
                    return null;
                }
                DialogueFile file = d.file;
                if (file != null) {
                    file.handle(i(op, "component"), i(op, "button") - 1);
                    return null;
                }
                return d.handle(i(op, "component"), i(op, "button") - 1);
            }
            case "timerRun": {
                Player p = who(op, players);
                AFUTimer t = (AFUTimer) p.timers.get(AFUTimer.class);
                if (t == null) return "none";
                return t.run(p);
            }
            case "timerAdd": {
                Player p = who(op, players);
                AFUTimer t = (AFUTimer) p.timers.get(AFUTimer.class);
                if (t == null) return "none";
                t.addTime(i(op, "index"), i(op, "logs"), i(op, "num"));
                return null;
            }
            case "timerParse": {
                Player p = who(op, players);
                AFUTimer t = new AFUTimer();
                JSONObject root = new JSONObject();
                root.put("beacons", op.get("beacons"));
                t.parse(root, p);
                p.timers.put(AFUTimer.class, t);
                return null;
            }
            case "timer": {
                Player p = who(op, players);
                AFUTimer t = (AFUTimer) p.timers.get(AFUTimer.class);
                return t == null ? "none" : timer(t, p);
            }
            case "beacon": {
                AFUBeacon b = AFUBeacon.Companion.forLocation(loc(op.get("at")));
                JSONObject o = new JSONObject();
                o.put("beacon", b.name());
                o.put("state", b.getState(who(op, players)).name());
                return o;
            }
            case "repaired":
                return AFURepairClimbHandler.Companion.isRepaired(who(op, players), AFUBeacon.valueOf((String) op.get("beacon")));
            case "player":
                return snapshot(who(op, players));
            default:
                throw new IllegalStateException("unknown op " + op.get("op"));
        }
    }
}
