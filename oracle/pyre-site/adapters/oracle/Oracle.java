package oracle;

import content.region.kandarin.handlers.PyreSiteListener;
import core.game.node.Node;
import core.game.node.entity.Entity;
import core.game.node.entity.combat.CombatStyle;
import core.game.node.entity.npc.AbstractNPC;
import core.game.node.entity.npc.NPC;
import core.game.node.entity.player.Player;
import core.game.node.scenery.Scenery;
import core.game.world.map.Location;
import java.io.BufferedReader;
import java.io.InputStreamReader;
import java.io.PrintStream;
import java.lang.reflect.Constructor;
import java.lang.reflect.Field;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.List;
import java.util.Map;
import kotlin.jvm.functions.Function1;
import kotlin.jvm.functions.Function2;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;
import org.json.simple.parser.JSONParser;

/**
 * Drives the unmodified PyreSiteListener (with FerociousBarbarianNPC and PeacefulBarbarianNPC) over the recording
 * world, one JSON case per line.
 *
 * Operations: `define` (defineListeners), `construct` (the "construct" handler on a scenery
 * [id, x, y, z, type, rotation]), `dest` (the destination override's location), `script` (the player's queued script
 * at a stage), `spirit` (a FerociousBarbarianNPC made at a tile, optionally inactive, set as the player's spirit
 * attribute as the ritual sets it), `tick` (an NPC's handleTickActions with the combat pulse's isAttacking answer),
 * `attackable` (isAttackable(player, MELEE, message)), `death` (finalizeDeath(player)), `move`, `hold` and `active` (a
 * player's location, an inventory amount or activity changes) and `player` (the inventory and attributes).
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

    private static List<Player> players;

    @SuppressWarnings("unchecked")
    private static JSONArray run(JSONObject c) throws Throwable {
        JSONObject s = (JSONObject) c.get("state");
        W.reset(s);
        // The listener's static usedLocations starts each case empty, as at boot.
        Field used = PyreSiteListener.class.getDeclaredField("usedLocations");
        used.setAccessible(true);
        ((List<?>) used.get(null)).clear();
        players = new ArrayList<>();
        for (Object p : (JSONArray) s.get("players")) players.add(new Player((JSONObject) p));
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
        if (e instanceof IllegalArgumentException) return "IllegalArgument: " + e.getMessage();
        return e.getClass().getName() + ": " + e.getMessage();
    }

    private static int i(JSONObject op, String key) { return ((Number) op.get(key)).intValue(); }
    private static Player who(JSONObject op) { return players.get(op.get("player") == null ? 0 : i(op, "player")); }
    private static Location at(Object o) {
        JSONArray a = (JSONArray) o;
        return new Location(((Number) a.get(0)).intValue(), ((Number) a.get(1)).intValue(), ((Number) a.get(2)).intValue());
    }
    private static Scenery scenery(JSONObject op) {
        JSONArray a = (JSONArray) op.get("site");
        int[] v = new int[6];
        for (int k = 0; k < 6; k++) v[k] = ((Number) a.get(k)).intValue();
        return new Scenery(v[0], new Location(v[1], v[2], v[3]), v[4], v[5]);
    }

    @SuppressWarnings("unchecked")
    private static Object step(JSONObject op) throws Throwable {
        switch ((String) op.get("op")) {
            case "define":
                new PyreSiteListener().defineListeners();
                return null;
            case "construct": {
                Function2<Player, Node, Boolean> h = (Function2<Player, Node, Boolean>) W.handlers.get("on");
                if (h == null) return "none";
                return h.invoke(who(op), scenery(op));
            }
            case "dest": {
                Function2<Entity, Node, Location> h = (Function2<Entity, Node, Location>) W.handlers.get("dest");
                if (h == null) return "none";
                return W.loc(h.invoke(who(op), scenery(op)));
            }
            case "script": {
                Function1<Integer, Boolean> script = W.scripts.get(who(op).name);
                if (script == null) return "none";
                return script.invoke(i(op, "stage"));
            }
            case "spirit": {
                Class<?> k = Class.forName("content.region.kandarin.handlers.FerociousBarbarianNPC");
                Constructor<?> ctor = k.getDeclaredConstructor(int.class, Location.class);
                ctor.setAccessible(true);
                NPC npc = (NPC) ctor.newInstance(752, at(op.get("at")));
                Object active = op.get("active");
                npc.active = active == null || (Boolean) active;
                if (op.get("target") != null) {
                    Field f = k.getDeclaredField("target");
                    f.setAccessible(true);
                    f.set(npc, players.get(i(op, "target")));
                }
                who(op).attributes.put("barbtraining:ferocious-spirit", npc);
                return W.name(npc);
            }
            case "tick": {
                NPC npc = W.npcs.get(i(op, "npc"));
                npc.attacking = (Boolean) op.get("attacking");
                npc.handleTickActions();
                return null;
            }
            case "attackable":
                return W.npcs.get(i(op, "npc")).isAttackable(who(op), CombatStyle.MELEE, (Boolean) op.get("message"));
            case "death":
                W.npcs.get(i(op, "npc")).finalizeDeath(who(op));
                return null;
            case "move":
                who(op).setLocation(at(op.get("at")));
                return null;
            case "hold":
                who(op).held.put(i(op, "id"), i(op, "amount"));
                return null;
            case "active":
                who(op).active = (Boolean) op.get("active");
                return null;
            case "npc": {
                NPC npc = W.npcs.get(i(op, "npc"));
                JSONObject o = new JSONObject();
                o.put("class", npc.getClass().getSimpleName());
                o.put("id", npc.getId());
                o.put("at", W.loc(npc.getLocation()));
                o.put("respawn", ((AbstractNPC) npc).isRespawn());
                o.put("aggressive", ((AbstractNPC) npc).isAggressive());
                return o;
            }
            case "player": {
                Player p = who(op);
                JSONObject o = new JSONObject();
                JSONObject h = new JSONObject();
                for (Map.Entry<Integer, Integer> e : p.held.entrySet()) if (e.getValue() != 0) h.put(e.getKey().toString(), e.getValue());
                o.put("inventory", h);
                JSONObject a = new JSONObject();
                for (Map.Entry<String, Object> e : p.attributes.entrySet())
                    a.put(e.getKey(), e.getValue() instanceof Integer ? e.getValue() : W.name(e.getValue()));
                o.put("attributes", a);
                return o;
            }
            default:
                throw new IllegalStateException("unknown op " + op.get("op"));
        }
    }
}
