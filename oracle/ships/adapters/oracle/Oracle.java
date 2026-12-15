package oracle;

import content.global.travel.ship.Ships;
import core.game.dialogue.DialogueFile;
import core.game.dialogue.DialoguePlugin;
import core.game.interaction.InteractionListener;
import core.game.interaction.OptionHandler;
import core.game.node.Node;
import core.game.node.entity.npc.NPC;
import core.game.node.entity.player.Player;
import core.game.node.scenery.Scenery;
import core.game.world.map.Location;
import java.io.BufferedReader;
import java.io.InputStreamReader;
import java.io.PrintStream;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;
import org.json.simple.parser.JSONParser;

/** Drives the ship travel classes over the recording world, one JSON case per line. */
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

    private static Node node(JSONObject op) {
        String type = (String) op.get("type");
        int id = integer(op, "id");
        if (type.equals("NPC")) return new NPC(id);
        JSONArray at = (JSONArray) op.get("at");
        Location l = at == null ? null : Location.create(((Number) at.get(0)).intValue(), ((Number) at.get(1)).intValue(), ((Number) at.get(2)).intValue());
        return new Scenery(id, l);
    }

    @SuppressWarnings({"unchecked", "rawtypes"})
    private static JSONArray run(JSONObject c) throws Throwable {
        // A copy: the calls write to the world, the case keeps its declared state.
        W.state = (JSONObject) new JSONParser().parse(((JSONObject) c.get("state")).toJSONString());
        W.dialogues = new HashMap<>();
        W.handlers = new HashMap<>();
        W.options = new HashMap<>();
        W.pulse = null;
        W.file = null;
        Player player = new Player();
        DialoguePlugin dialogue = null;
        JSONArray results = new JSONArray();
        for (Object o : (JSONArray) c.get("ops")) {
            JSONObject op = (JSONObject) o;
            W.trace = new JSONArray();
            JSONObject result = new JSONObject();
            try {
                String kind = (String) op.get("op");
                if (kind.equals("register")) {
                    // ClassScanner: a DialoguePlugin's no-argument constructor then init(); an OptionHandler's
                    // newInstance(null); an InteractionListener's defineListeners().
                    Object plugin = Class.forName((String) op.get("class")).getDeclaredConstructor().newInstance();
                    if (plugin instanceof DialoguePlugin) {
                        ((DialoguePlugin) plugin).init();
                    } else if (plugin instanceof OptionHandler) {
                        ((OptionHandler) plugin).newInstance(null);
                    } else {
                        ((InteractionListener) plugin).defineListeners();
                    }
                } else if (kind.equals("open")) {
                    // DialogueInterpreter.open(key, npc[, true]): newInstance(player), then open(args).
                    DialoguePlugin proto = W.dialogues.get(integer(op, "key"));
                    if (proto == null) {
                        result.put("none", true);
                    } else {
                        dialogue = proto.newInstance(player);
                        List<Object> args = new ArrayList<>();
                        args.add(new NPC(integer(op, "npc")));
                        if (Boolean.TRUE.equals(op.get("fare"))) args.add(true);
                        result.put("open", dialogue.open(args.toArray()));
                        result.put("stage", dialogue.getStage());
                    }
                } else if (kind.equals("handle")) {
                    result.put("handled", dialogue.handle(0, integer(op, "button")));
                    result.put("stage", dialogue.getStage());
                } else if (kind.equals("interact")) {
                    // InteractionListeners.run: the id's handler, else the option's.
                    String type = (String) op.get("type");
                    String option = (String) op.get("option");
                    Object h = W.handlers.get(type + "|" + integer(op, "id") + "|" + option);
                    if (h == null) h = W.handlers.get(type + "|" + option);
                    if (h == null) {
                        result.put("none", true);
                    } else {
                        result.put("result", ((kotlin.jvm.functions.Function2<Object, Object, Boolean>) h).invoke(player, node(op)));
                    }
                } else if (kind.equals("option")) {
                    // The definition's handler for "option:<name>", then handle(player, node, option).
                    String type = (String) op.get("type");
                    String option = (String) op.get("option");
                    Object h = W.options.get((type.equals("NPC") ? "npc|" : "scenery|") + integer(op, "id") + "|option:" + option);
                    if (h == null) {
                        result.put("none", true);
                    } else {
                        result.put("result", ((OptionHandler) h).handle(player, node(op), option));
                    }
                } else if (kind.equals("file")) {
                    // The opened DialogueFile's handle(component, button).
                    DialogueFile file = W.file;
                    file.handle(0, integer(op, "button"));
                    result.put("stage", file.getStage());
                } else if (kind.equals("sail")) {
                    Ships.valueOf((String) op.get("ship")).sail(player);
                } else if (kind.equals("pulse")) {
                    result.put("done", W.pulse.pulse());
                } else if (kind.equals("ships")) {
                    JSONArray table = new JSONArray();
                    for (Ships s : Ships.values()) {
                        JSONArray row = new JSONArray();
                        row.add(s.name());
                        row.add(s.getLocation().getX());
                        row.add(s.getLocation().getY());
                        row.add(s.getLocation().getZ());
                        row.add(s.getConfig());
                        row.add(s.getDelay());
                        row.add(s.getName());
                        table.add(row);
                    }
                    result.put("ships", table);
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
