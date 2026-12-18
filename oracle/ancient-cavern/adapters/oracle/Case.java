package oracle;

import content.global.skill.slayer.dungeon.AncientCavern;
import core.game.interaction.Option;
import core.game.node.entity.player.Player;
import core.game.node.scenery.Scenery;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;
import org.json.simple.parser.JSONParser;

/** Drives AncientCavern over the recording world for one case (in a fresh class loader). */
public final class Case {
    private static final Player PLAYER = new Player();
    private static AncientCavern zone;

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
            results.add(result);
        }
        c.put("expected", results);
        return c.toJSONString();
    }

    private static int num(JSONObject op, String key) {
        return W.num(op.get(key));
    }

    private static Scenery scenery(JSONObject op) {
        return new Scenery(num(op, "id"), W.toLoc(op.get("at")));
    }

    @SuppressWarnings("unchecked")
    private static Object op(JSONObject op) throws Throwable {
        String kind = (String) op.get("op");
        switch (kind) {
            case "init":
                // The class scan's newInstance(null).
                zone = new AncientCavern();
                zone.newInstance(null);
                return null;
            case "dive":
                if (W.handler == null) return "unregistered";
                return W.handler.handle(PLAYER, scenery(op), (String) op.get("option"));
            case "dest":
                // MovementPulse: optionHandler.getDestination(mover, destination).
                if (W.handler == null) return "unregistered";
                return W.loc(W.handler.getDestination(PLAYER, scenery(op)));
            case "interact":
                return zone.interact(PLAYER, scenery(op), new Option((String) op.get("option")));
            case "pulse":
                if (num(op, "k") >= W.pulses.size()) return "no pulse";
                return W.pulses.get(num(op, "k")).pulse();
            case "file":
                if (W.file == null) return "no file";
                W.file.handle(0, num(op, "button"));
                return W.file.getStage();
            case "close_overlay_event":
                if (W.overlay == null || W.overlay.getCloseEvent() == null) return "no close event";
                return W.overlay.getCloseEvent().close(PLAYER, W.overlay);
            case "set":
                JSONObject values = (JSONObject) op.get("state");
                for (Object k : values.keySet()) W.state.put(k, values.get(k));
                return null;
            default:
                throw new IllegalArgumentException(kind);
        }
    }
}
