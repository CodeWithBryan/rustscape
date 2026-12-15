package oracle;

import core.game.component.Component;
import core.game.interaction.OptionHandler;
import core.game.node.entity.player.Player;
import core.game.node.scenery.Scenery;
import core.game.world.map.Location;
import core.plugin.Plugin;
import java.io.BufferedReader;
import java.io.InputStreamReader;
import java.io.PrintStream;
import java.nio.charset.StandardCharsets;
import java.util.HashMap;
import java.util.Map;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;
import org.json.simple.parser.JSONParser;

/** Drives the dungeon entrance handlers over the recording world, one JSON case per line. */
public final class Oracle {
    private static final Player PLAYER = new Player();
    private static final Map<String, Plugin<Object>> HANDLERS = new HashMap<>();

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
        // A copy: the replacements write to the world, the case keeps its declared state.
        W.state = (JSONObject) new JSONParser().parse(((JSONObject) c.get("state")).toJSONString());
        W.player = location((JSONArray) W.state.get("player"));
        W.attributes.clear();
        W.components.clear();
        W.listeners.clear();
        W.useWith.clear();
        W.script = null;
        W.action = null;
        W.option = "INVALID";
        HANDLERS.clear();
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

    private static Scenery scenery(JSONObject op) {
        int rotation = op.get("rotation") == null ? 0 : ((Number) op.get("rotation")).intValue();
        return new Scenery(((Number) op.get("node")).intValue(), location((JSONArray) op.get("at")), rotation);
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
                HANDLERS.put((String) op.get("class"), plugin);
                return W.registrations;
            }
            case "handle":
                return ((OptionHandler) HANDLERS.get((String) op.get("class"))).handle(PLAYER, scenery(op), (String) op.get("option"));
            case "destination": {
                Location at = ((OptionHandler) HANDLERS.get((String) op.get("class"))).getDestination(PLAYER, scenery(op));
                return at == null ? null : W.tile(at);
            }
            case "button": {
                int id = ((Number) op.get("component")).intValue();
                return W.components.get(id).handle(PLAYER, new Component(id), ((Number) op.get("opcode")).intValue(),
                        ((Number) op.get("button")).intValue(), ((Number) op.get("slot")).intValue(), ((Number) op.get("item")).intValue());
            }
            case "define": {
                // ClassScanner's InteractionListener branch: the no-argument constructor, then defineListeners().
                W.registrations = new JSONArray();
                core.game.interaction.InteractionListener listener = (core.game.interaction.InteractionListener) Class.forName((String) op.get("class")).getDeclaredConstructor().newInstance();
                listener.defineListeners();
                return W.registrations;
            }
            case "interact": {
                // The handler the registry finds for (type, id, option), invoked with the player and the node.
                String option = (String) op.get("option");
                kotlin.jvm.functions.Function2<Object, Object, Boolean> handler = W.listeners.get(((Number) op.get("type")).intValue() + ":" + ((Number) op.get("node")).intValue() + ":" + option.toLowerCase());
                if (handler == null) return "none";
                W.option = option.toLowerCase();
                return handler.invoke(PLAYER, scenery(op));
            }
            case "use": {
                // UseWithHandler.HANDLERS' handler for (OBJECT_TYPE, the scenery id), with the item used on it.
                core.game.interaction.UseWithHandler handler = W.useWith.get(core.game.interaction.UseWithHandler.OBJECT_TYPE + ":" + ((Number) op.get("node")).intValue());
                if (handler == null) return "none";
                core.game.node.item.Item item = new core.game.node.item.Item(((Number) op.get("item")).intValue(), ((Number) op.get("amount")).intValue());
                return handler.handle(new core.game.interaction.NodeUsageEvent(PLAYER, 0, item, scenery(op)));
            }
            case "script":
                // The queued script's run at a stage (the script processor's call).
                return W.script.invoke(((Number) op.get("stage")).intValue());
            case "dialogueAction":
                W.action.handle(PLAYER, ((Number) op.get("button")).intValue());
                return null;
            case "at":
                W.player = location((JSONArray) op.get("at"));
                return null;
            case "attribute":
                // A scenery attribute as another class would set it (WildernessDitchPlugin's "wildy_ditch").
                W.attributes.put((String) op.get("key"), scenery(op));
                return null;
            default:
                throw new IllegalArgumentException(kind);
        }
    }
}
