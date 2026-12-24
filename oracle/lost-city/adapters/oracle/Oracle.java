package oracle;

import content.region.misthalin.lumbridge.quest.lostcity.LostCityListeners;
import content.region.misthalin.lumbridge.quest.lostcity.TreeSpiritNPC;
import core.game.node.Node;
import core.game.node.entity.Entity;
import core.game.node.entity.npc.AbstractNPC;
import core.game.node.entity.npc.NPC;
import core.game.node.entity.player.Player;
import core.game.node.item.Item;
import core.game.node.scenery.Scenery;
import core.game.world.map.Location;
import java.io.BufferedReader;
import java.io.InputStreamReader;
import java.io.PrintStream;
import java.nio.charset.StandardCharsets;
import kotlin.jvm.functions.Function2;
import kotlin.jvm.functions.Function3;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;
import org.json.simple.parser.JSONParser;

/**
 * Drives the unmodified LostCityListeners and TreeSpiritNPC over the recording world, one JSON case per line.
 *
 * Operations: `define` (defineListeners), `door` (the DOOR_2406 "open" handler on a door at "at"), `use` (the knife on
 * the branch), `pulse` (the submitted pulse's pulse()), `task` (the runTask body), `spirit` (a TreeSpiritNPC(655, at)),
 * `construct` (an NPC's construct(id, at)), `ids` (getIds), `target` (the spirit's target: the player, or null),
 * `tick` (handleTickActions), `death` (finalizeDeath by the player, or by an NPC), `move` and `active` (the player's
 * location or activity changes).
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

    private static Player player;

    @SuppressWarnings("unchecked")
    private static JSONArray run(JSONObject c) throws Throwable {
        W.reset((JSONObject) c.get("state"));
        W.trace = new JSONArray();
        player = new Player();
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
        return e.getClass().getName() + ": " + e.getMessage();
    }

    private static int i(JSONObject op, String key) { return ((Number) op.get(key)).intValue(); }
    private static Location at(Object o) {
        JSONArray a = (JSONArray) o;
        return new Location(((Number) a.get(0)).intValue(), ((Number) a.get(1)).intValue(), ((Number) a.get(2)).intValue());
    }

    @SuppressWarnings("unchecked")
    private static Object step(JSONObject op) throws Throwable {
        switch ((String) op.get("op")) {
            case "define":
                new LostCityListeners().defineListeners();
                return null;
            case "door": {
                Function2<Player, Node, Boolean> h = (Function2<Player, Node, Boolean>) W.handlers.get("on");
                if (h == null) return "none";
                return h.invoke(player, new Scenery(2406, at(op.get("at"))));
            }
            case "use": {
                Function3<Player, Node, Node, Boolean> h = (Function3<Player, Node, Node, Boolean>) W.handlers.get("use");
                if (h == null) return "none";
                return h.invoke(player, new Item(946, 1), new Item(771, 1));
            }
            case "pulse":
                if (W.pulse == null) return "none";
                return W.pulse.pulse();
            case "task":
                if (W.task == null) return "none";
                W.task.invoke();
                return null;
            case "spirit":
                return W.name(new TreeSpiritNPC(655, at(op.get("at"))));
            case "construct": {
                AbstractNPC npc = (AbstractNPC) W.npcs.get(i(op, "npc"));
                return W.name(npc.construct(i(op, "id"), at(op.get("at"))));
            }
            case "ids": {
                JSONArray a = new JSONArray();
                for (int id : ((AbstractNPC) W.npcs.get(i(op, "npc"))).getIds()) a.add(id);
                return a;
            }
            case "target": {
                TreeSpiritNPC npc = (TreeSpiritNPC) W.npcs.get(i(op, "npc"));
                npc.setTarget(Boolean.TRUE.equals(op.get("player")) ? player : null);
                return null;
            }
            case "tick":
                W.npcs.get(i(op, "npc")).handleTickActions();
                return null;
            case "death": {
                Entity killer = op.get("by") == null ? player : W.npcs.get(i(op, "by"));
                W.npcs.get(i(op, "npc")).finalizeDeath(killer);
                return null;
            }
            case "move":
                player.setLocation(at(op.get("at")));
                return null;
            case "active":
                player.active = (Boolean) op.get("active");
                return null;
            default:
                throw new IllegalStateException("unknown op " + op.get("op"));
        }
    }
}
