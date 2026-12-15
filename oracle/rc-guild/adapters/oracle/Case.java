package oracle;

import content.region.misthalin.wiztower.handlers.rcguild.MapTableInterface;
import content.region.misthalin.wiztower.handlers.rcguild.RunecraftingGuildListeners;
import content.region.misthalin.wiztower.handlers.rcguild.TokenExchangeInterface;
import core.game.component.Component;
import core.game.node.Node;
import core.game.node.entity.player.Player;
import core.game.node.item.Item;
import core.game.node.scenery.Scenery;
import java.util.HashMap;
import java.util.Map;
import kotlin.jvm.functions.Function1;
import kotlin.jvm.functions.Function2;
import kotlin.jvm.functions.Function3;
import kotlin.jvm.functions.Function6;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;
import org.json.simple.parser.JSONParser;

/** Drives the guild's classes over the recording world for one case (in a fresh class loader). */
public final class Case {
    private static final Map<String, Player> players = new HashMap<>();

    @SuppressWarnings("unchecked")
    public static String run(String line) throws Throwable {
        JSONObject c = (JSONObject) new JSONParser().parse(line);
        W.state = (JSONObject) new JSONParser().parse(((JSONObject) c.get("state")).toJSONString());
        JSONArray results = new JSONArray();
        for (Object o : (JSONArray) c.get("ops")) {
            JSONObject op = (JSONObject) o;
            W.trace = new JSONArray();
            JSONObject result = new JSONObject();
            try {
                result.put("result", op(op));
            } catch (RuntimeException e) {
                result.put("throws", e instanceof NullPointerException ? "Null" : e.getClass().getName());
            }
            result.put("trace", W.trace);
            // A copy: the declared state changes after this operation.
            result.put("players", new JSONParser().parse(org.json.simple.JSONValue.toJSONString(W.state.get("players"))));
            results.add(result);
        }
        c.put("expected", results);
        return c.toJSONString();
    }

    private static Player player(JSONObject op) {
        String name = (String) op.getOrDefault("player", "a");
        return players.computeIfAbsent(name, Player::new);
    }

    private static int num(JSONObject op, String key) {
        return W.num(op.get(key));
    }

    @SuppressWarnings("unchecked")
    private static Object op(JSONObject op) throws Throwable {
        String kind = (String) op.get("op");
        switch (kind) {
            case "init": {
                // The class scan: each listener's define call.
                W.registrations = new JSONArray();
                new RunecraftingGuildListeners().defineListeners();
                new TokenExchangeInterface().defineInterfaceListeners();
                new MapTableInterface().defineInterfaceListeners();
                return W.registrations;
            }
            case "set": {
                JSONObject p = W.player((String) op.getOrDefault("player", "a"));
                p.put(op.get("key"), new JSONParser().parse(org.json.simple.JSONValue.toJSONString(op.get("value"))));
                return null;
            }
            case "handle": {
                String type = (String) op.get("type");
                int id = num(op, "id");
                Object h = W.handlers.get(type + "|" + id + "|" + op.get("option"));
                if (h == null) return "unregistered";
                Node node;
                if (type.equals("ITEM")) {
                    Item item = new Item(id, 1);
                    item.slot = W.num(op.getOrDefault("slot", 0));
                    node = item;
                } else node = new Scenery(id, op.get("at") == null ? null : W.toLoc(op.get("at")));
                return ((Function2<Object, Object, Object>) h).invoke(player(op), node);
            }
            case "use": {
                Object h = W.handlers.get("use|" + num(op, "used") + "|" + num(op, "target"));
                if (h == null) return "unregistered";
                return ((Function3<Object, Object, Object, Object>) h).invoke(player(op), new Item(num(op, "used"), 1), new Scenery(num(op, "target"), null));
            }
            case "iface.open": {
                Object h = W.ifaceOpen.get(num(op, "id"));
                if (h == null) return "unregistered";
                return ((Function2<Object, Object, Object>) h).invoke(player(op), new Component(num(op, "id")));
            }
            case "iface.close": {
                Object h = W.ifaceClose.get(num(op, "id"));
                if (h == null) return "unregistered";
                return ((Function2<Object, Object, Object>) h).invoke(player(op), new Component(num(op, "id")));
            }
            case "iface.button": {
                Object h = W.ifaceOn.get(num(op, "id"));
                if (h == null) return "unregistered";
                return ((Function6<Object, Object, Object, Object, Object, Object, Object>) h)
                    .invoke(player(op), new Component(num(op, "id")), num(op, "opcode"), num(op, "button"), W.num(op.getOrDefault("slot", -1)), -1);
            }
            case "input": {
                Object h = W.input;
                if (h == null) return "none";
                ((Function1<Object, Object>) h).invoke(W.num(op.get("value")));
                return null;
            }
            default:
                throw new IllegalArgumentException(kind);
        }
    }
}
