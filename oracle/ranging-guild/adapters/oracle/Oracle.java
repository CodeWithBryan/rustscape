package oracle;

import content.region.kandarin.seers.handlers.RangingGuildPlugin;
import core.game.component.Component;
import core.game.component.ComponentPlugin;
import core.game.dialogue.DialoguePlugin;
import core.game.node.entity.npc.NPC;
import core.game.node.entity.player.Player;
import core.game.node.scenery.Scenery;
import core.game.world.map.Location;
import java.io.BufferedReader;
import java.io.InputStreamReader;
import java.io.PrintStream;
import java.nio.charset.StandardCharsets;
import java.util.HashMap;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;
import org.json.simple.parser.JSONParser;

/** Drives RangingGuildPlugin over the recording world, one JSON case per line. */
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

    private static int integer(JSONObject op, String key) {
        return ((Number) op.get(key)).intValue();
    }

    private static Location location(JSONObject op) {
        JSONArray at = (JSONArray) op.get("at");
        return Location.create(((Number) at.get(0)).intValue(), ((Number) at.get(1)).intValue(), ((Number) at.get(2)).intValue());
    }

    @SuppressWarnings("unchecked")
    private static JSONArray run(JSONObject c) throws Throwable {
        // A copy: the calls write to the world, the case keeps its declared state.
        W.state = (JSONObject) new JSONParser().parse(((JSONObject) c.get("state")).toJSONString());
        W.dialogues = new HashMap<>();
        W.components = new HashMap<>();
        W.pulse = null;
        Player player = new Player();
        RangingGuildPlugin plugin = new RangingGuildPlugin();
        DialoguePlugin dialogue = null;
        JSONArray results = new JSONArray();
        for (Object o : (JSONArray) c.get("ops")) {
            JSONObject op = (JSONObject) o;
            W.trace = new JSONArray();
            JSONObject result = new JSONObject();
            try {
                String kind = (String) op.get("op");
                if (kind.equals("register")) {
                    // ClassScanner: the plugin's newInstance(null).
                    plugin.newInstance(null);
                } else if (kind.equals("open")) {
                    // DialogueInterpreter.open(key, npc...): newInstance(player), then open(args).
                    DialoguePlugin proto = W.dialogues.get(integer(op, "key"));
                    if (proto == null) {
                        result.put("none", true);
                    } else {
                        dialogue = proto.newInstance(player);
                        Object npc = op.get("npc");
                        Object[] args = npc == null ? new Object[] { integer(op, "key") } : new Object[] { new NPC(((Number) npc).intValue()) };
                        result.put("open", dialogue.open(args));
                        result.put("stage", dialogue.getStage());
                    }
                } else if (kind.equals("advisor")) {
                    // TowerAdvisor is never initialised: an instance of it, opened as the interpreter would.
                    DialoguePlugin proto = plugin.new TowerAdvisor();
                    dialogue = proto.newInstance(player);
                    result.put("open", dialogue.open(new Object[] { new NPC(integer(op, "npc")) }));
                    result.put("ids", dialogue.getIds().length);
                    result.put("stage", dialogue.getStage());
                } else if (kind.equals("handle")) {
                    result.put("handled", dialogue.handle(0, integer(op, "button")));
                    result.put("stage", dialogue.getStage());
                } else if (kind.equals("component")) {
                    ComponentPlugin component = W.components.get(integer(op, "iface"));
                    if (component == null) {
                        result.put("none", true);
                    } else {
                        result.put("handled", component.handle(player, new Component(integer(op, "iface")), 0, integer(op, "button"), 0, 0));
                    }
                } else if (kind.equals("startPulse")) {
                    // player.getPulseManager().run(new ArcheryCompetitionPulse(player, target)).
                    player.getPulseManager().run(new RangingGuildPlugin.ArcheryCompetitionPulse(player, new Scenery(2513, location(op))));
                } else if (kind.equals("pulse")) {
                    result.put("done", W.pulse.pulse());
                    result.put("delay", W.pulse.getDelay());
                } else {
                    throw new IllegalArgumentException(kind);
                }
            } catch (RuntimeException e) {
                result.put("throws", e instanceof NullPointerException ? "Null" : e.getClass().getName());
            }
            result.put("trace", W.trace);
            results.add(result);
        }
        return results;
    }
}
