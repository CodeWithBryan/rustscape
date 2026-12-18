package oracle;

import content.minigame.pyramidplunder.PyramidPlunderMummyNPC;
import content.minigame.pyramidplunder.PyramidPlunderNPC;
import content.minigame.pyramidplunder.PyramidPlunderSwarmNPC;
import core.game.node.entity.Entity;
import core.game.node.entity.combat.CombatStyle;
import core.game.node.entity.player.Player;
import java.util.HashMap;
import java.util.Map;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;
import org.json.simple.parser.JSONParser;

/** Drives one Pyramid Plunder attacker over the recording world for one case (in a fresh class loader). */
public final class Case {
    private static final Map<String, Player> PLAYERS = new HashMap<>();
    private static PyramidPlunderNPC npc;

    /** An entity that is no player (another NPC's stand-in). */
    private static final class Other extends Entity {
        Other() {
            tag = "other-npc";
        }
    }

    private static Entity entity(String tag) {
        if (tag.equals("other-npc")) return new Other();
        return PLAYERS.computeIfAbsent(tag, Player::new);
    }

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
            if (npc != null) {
                result.put("dialogue", npc.dialoguePlayer == null ? null : npc.dialoguePlayer.tag);
                result.put("location", W.loc(npc.getLocation()));
                result.put("timeUp", npc.isTimeUp());
            }
            results.add(result);
        }
        c.put("expected", results);
        return c.toJSONString();
    }

    @SuppressWarnings("unchecked")
    private static Object op(JSONObject op) {
        String kind = (String) op.get("op");
        switch (kind) {
            case "spawn": {
                // PyramidPlunderMinigame's sarcophagus or chest: new X(player.location, player),
                // isRespawn = false, init(), attack(player).
                Player player = (Player) entity("p");
                npc = op.get("kind").equals("mummy")
                    ? new PyramidPlunderMummyNPC(player.getLocation(), player)
                    : new PyramidPlunderSwarmNPC(player.getLocation(), player);
                npc.setRespawn(false);
                npc.init();
                npc.attack(player);
                return null;
            }
            case "tick":
                npc.handleTickActions();
                return null;
            case "attackable": {
                Object style = op.get("style");
                return npc.isAttackable(entity((String) op.get("by")),
                    style == null ? null : CombatStyle.valueOf((String) style), (Boolean) op.get("message"));
            }
            case "multi":
                return npc.isIgnoreMultiBoundaries(entity((String) op.get("victim")));
            case "inactivity":
                npc.onRegionInactivity();
                return null;
            case "set": {
                JSONObject values = (JSONObject) op.get("state");
                for (Object k : values.keySet()) W.state.put(k, values.get(k));
                if (op.containsKey("dialogue")) {
                    Object d = op.get("dialogue");
                    npc.dialoguePlayer = d == null ? null : (Player) entity((String) d);
                }
                return null;
            }
            default:
                throw new IllegalArgumentException(kind);
        }
    }
}
