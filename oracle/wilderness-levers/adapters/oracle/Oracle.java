package oracle;

import core.ServerConstants;
import core.game.dialogue.DialogueInterpreter;
import core.game.dialogue.Topic;
import core.game.interaction.OptionHandler;
import core.game.node.entity.player.Player;
import core.game.node.scenery.Scenery;
import core.game.world.map.Location;
import core.plugin.Plugin;
import java.io.BufferedReader;
import java.io.InputStreamReader;
import java.io.PrintStream;
import java.nio.charset.StandardCharsets;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;
import org.json.simple.parser.JSONParser;

/** Drives the Wilderness lever classes over the recording world, one JSON case per line. */
public final class Oracle {
    private static Player PLAYER;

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
        W.player = location((JSONArray) W.state.get("player"));
        ServerConstants.ENHANCED_DEEP_WILDERNESS = W.flag("enhanced");
        W.attributes.clear();
        JSONObject attributes = (JSONObject) W.state.get("attributes");
        if (attributes != null) W.attributes.putAll(attributes);
        W.handlers.clear();
        W.listeners.clear();
        W.pulses.clear();
        W.dialogue = null;
        W.file = null;
        DialogueInterpreter.PLUGINS.clear();
        PLAYER = new Player();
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

    private static Location location(JSONArray at) {
        return Location.create(((Number) at.get(0)).intValue(), ((Number) at.get(1)).intValue(), ((Number) at.get(2)).intValue());
    }

    private static int i(JSONObject op, String key) { return ((Number) op.get(key)).intValue(); }

    private static Scenery scenery(JSONObject op) {
        int rotation = op.get("rotation") == null ? 0 : i(op, "rotation");
        return new Scenery(i(op, "node"), location((JSONArray) op.get("at")), rotation);
    }

    /** DialogueInterpreter.handle for a plugin whose file is W.file (EmptyPlugin's): the end check, the topics, the file. */
    private static void fileButton(core.game.dialogue.DialogueFile file, int component, int button) {
        if (file.getStage() == core.tools.DialogueConstKt.END_DIALOGUE) {
            PLAYER.getDialogueInterpreter().close();
            return;
        }
        java.util.List<Topic<?>> topics = PLAYER.getDialogueInterpreter().activeTopics;
        if (!topics.isEmpty() && button >= 2) {
            Topic<?> topic = topics.get(button - 2);
            if (!topic.getSkipPlayer()) W.emit("sendDialogues", "player", topic.getExpr().name(), topic.getText());
            if (topic.getToStage() instanceof Integer) file.setStage((Integer) topic.getToStage());
            topics.clear();
            if (topic.getSkipPlayer()) fileButton(file, component, button);
            return;
        }
        file.handle(component, button - 1);
    }

    @SuppressWarnings("unchecked")
    private static Object step(JSONObject op) throws Throwable {
        String kind = (String) op.get("op");
        switch (kind) {
            case "register": {
                // ClassScanner: the no-argument constructor, then newInstance(null).
                W.registrations = new JSONArray();
                Plugin<Object> plugin = (Plugin<Object>) Class.forName((String) op.get("class")).getDeclaredConstructor().newInstance();
                plugin.newInstance(null);
                return W.registrations;
            }
            case "handle":
                return W.handlers.get((String) op.get("class")).handle(PLAYER, scenery(op), (String) op.get("option"));
            case "destination": {
                Location at = W.handlers.get((String) op.get("class")).getDestination(PLAYER, scenery(op));
                return at == null ? null : W.tile(at);
            }
            case "define": {
                W.registrations = new JSONArray();
                core.game.interaction.InteractionListener listener = (core.game.interaction.InteractionListener) Class.forName((String) op.get("class")).getDeclaredConstructor().newInstance();
                listener.defineListeners();
                return W.registrations;
            }
            case "interact": {
                kotlin.jvm.functions.Function2<Player, core.game.node.Node, Boolean> handler = W.listeners.get("1:" + i(op, "node") + ":" + ((String) op.get("option")).toLowerCase());
                if (handler == null) return "none";
                return handler.invoke(PLAYER, scenery(op));
            }
            case "pulse":
                // The submitted pulse's pulse() (the pulser's call once its delay has passed).
                if (i(op, "index") >= W.pulses.size()) return "none";
                return W.pulses.get(i(op, "index")).pulse();
            case "dialogue": {
                // The interpreter's open(key, set, id): the plugin's newInstance(player), then open(args).
                core.game.dialogue.DialoguePlugin proto = DialogueInterpreter.PLUGINS.get(DialogueInterpreter.getDialogueKey("wilderness-lever"));
                if (proto == null) return "none";
                Class<?> sets = Class.forName("content.region.kandarin.ardougne.handlers.WildernessLeverPlugin$LeverSets");
                Object set = null;
                for (Object e : sets.getEnumConstants()) if (((Enum<?>) e).name().equals(op.get("set"))) set = e;
                W.dialogue = proto.newInstance(PLAYER);
                return W.dialogue.open(set, i(op, "id"));
            }
            case "talk": {
                // The interpreter's handle for a plugin without a file: handle(interfaceId, buttonId), then the stage.
                core.game.dialogue.DialoguePlugin d = W.dialogue;
                if (d == null) return "none";
                JSONArray out = new JSONArray();
                out.add(d.handle(i(op, "component"), i(op, "button")));
                out.add(d.getStage());
                return out;
            }
            case "file": {
                // The interpreter's handle(component, button) with the file opened by openDialogue (button 0 at the
                // start is EmptyPlugin.open's handle(0, 0)); the file's stage after.
                core.game.dialogue.DialogueFile f = W.file;
                if (f == null) return "none";
                fileButton(f, i(op, "component"), i(op, "button"));
                return f.getStage();
            }
            case "at":
                W.player = location((JSONArray) op.get("at"));
                return null;
            default:
                throw new IllegalArgumentException(kind);
        }
    }
}
