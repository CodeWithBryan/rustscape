package oracle;

import content.minigame.fog.FOGRewardsInterface;
import content.minigame.fog.FogInteractionHandler;
import content.minigame.fog.ReggieDialogue;
import core.game.component.Component;
import core.game.component.ComponentPlugin;
import core.game.dialogue.DialoguePlugin;
import core.game.interaction.PluginInteraction;
import core.game.node.entity.player.Player;
import core.game.node.scenery.Scenery;
import core.game.world.GameSettings;
import core.game.world.GameWorld;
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
 * Drives the unmodified Fist of Guthix classes over the recording world, one JSON case per line.
 *
 * Operations: `boot` (the scan's newInstance of FOGRewardsInterface and FogInteractionHandler, then ReggieDialogue
 * registered by id), `talk` (DialogueInterpreter.open(7601): the plugin's newInstance, then open), `handle` (the
 * current plugin's handle(component, button - 1), as the interpreter routes it), `button` (component 732's plugin's
 * handle(player, component, opcode, button, slot, item)), `ladder` (the OBJECT plugin interaction's handle(player,
 * scenery)), `arrive` (the pulse the player's pulse manager runs: its pulse()) and `player` (the inventory and the
 * open dialogue).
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
    private static JSONArray run(JSONObject c) throws Throwable {
        JSONObject s = (JSONObject) c.get("state");
        W.reset(s);
        Object allow = s.get("allowTokens");
        GameWorld.INSTANCE.setSettings(allow == null ? null : new GameSettings((Boolean) allow));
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
    private static Player who(JSONObject op, List<Player> players) {
        return players.get(op.get("player") == null ? 0 : i(op, "player"));
    }

    @SuppressWarnings("unchecked")
    private static Object step(JSONObject op, List<Player> players) throws Throwable {
        switch ((String) op.get("op")) {
            case "boot": {
                // scan.initializable, in its order: FOGRewardsInterface, FogInteractionHandler, ReggieDialogue.
                new FOGRewardsInterface().newInstance(null);
                new FogInteractionHandler().newInstance(null);
                DialoguePlugin reggie = new ReggieDialogue(null);
                for (int id : reggie.getIds()) W.dialogues.put(id, reggie);
                return null;
            }
            case "talk":
                return who(op, players).getDialogueInterpreter().open(i(op, "npc"));
            case "handle": {
                DialoguePlugin d = who(op, players).getDialogueInterpreter().current;
                if (d == null) return "none";
                return d.handle(i(op, "component"), i(op, "button") - 1);
            }
            case "button": {
                ComponentPlugin plugin = W.components.get(732);
                if (plugin == null) return "none";
                return plugin.handle(who(op, players), new Component(732), i(op, "opcode"), i(op, "button"), i(op, "slot"), i(op, "item"));
            }
            case "ladder": {
                PluginInteraction plugin = W.objects.get(i(op, "id"));
                if (plugin == null) return "none";
                JSONArray at = (JSONArray) op.get("at");
                Location l = new Location(((Number) at.get(0)).intValue(), ((Number) at.get(1)).intValue(), ((Number) at.get(2)).intValue());
                return plugin.handle(who(op, players), new Scenery(i(op, "id"), l));
            }
            case "arrive": {
                Player p = who(op, players);
                if (p.pulse == null) return "none";
                return p.pulse.pulse();
            }
            case "player": {
                Player p = who(op, players);
                JSONObject o = new JSONObject();
                JSONObject h = new JSONObject();
                for (Map.Entry<Integer, Integer> e : new TreeMap<>(p.held).entrySet()) if (e.getValue() != 0) h.put(e.getKey().toString(), e.getValue());
                o.put("inventory", h);
                DialoguePlugin d = p.getDialogueInterpreter().current;
                o.put("dialogue", d == null ? null : d.getClass().getSimpleName());
                o.put("stage", d == null ? null : d.stage);
                return o;
            }
            default:
                throw new IllegalStateException("unknown op " + op.get("op"));
        }
    }
}
