package oracle;

import content.region.fremennik.rellekka.handlers.RockCrabNPC;
import core.game.node.entity.Entity;
import core.game.node.entity.combat.BattleState;
import core.game.node.entity.npc.AbstractNPC;
import core.game.node.entity.npc.agg.AggressiveBehavior;
import core.game.world.map.Location;
import java.io.BufferedReader;
import java.io.InputStreamReader;
import java.io.PrintStream;
import java.lang.reflect.Field;
import java.nio.charset.StandardCharsets;
import java.util.HashMap;
import java.util.Map;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;
import org.json.simple.parser.JSONParser;

/**
 * Drives the unmodified RockCrabNPC over the recording world, one JSON case per line.
 *
 * Operations: `new` (new RockCrabNPC(id, location): the crab every later operation acts on), `proto` (the scan's
 * new RockCrabNPC(), its getIds and construct(id, location)), `ignore` (AGGRO_BEHAVIOR.ignoreCombatLevelDifference),
 * `select` (AGGRO_BEHAVIOR.canSelectTarget(entity, target)), `attack` (onAttack(target), a null target allowed),
 * `tick` (handleTickActions), `impact` (sendImpact of a battle state with the given hit; the result is the hit
 * after), `move` (an entity's location set by the world), `flags` (an entity's declared flags). Every result also
 * carries the crab's id and its private aggressor and target fields.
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

    static final class Mob extends Entity {
        Mob(String name, Location l) { super(name, l); }
    }

    private static Location at(Object o) {
        if (o == null) return null;
        JSONArray a = (JSONArray) o;
        return Location.create(((Number) a.get(0)).intValue(), ((Number) a.get(1)).intValue(), ((Number) a.get(2)).intValue());
    }

    private static RockCrabNPC crab;
    private static final Map<String, Entity> mobs = new HashMap<>();

    @SuppressWarnings("unchecked")
    private static JSONArray run(JSONObject c) throws Throwable {
        JSONObject s = (JSONObject) c.get("state");
        W.reset(s);
        crab = null;
        mobs.clear();
        for (Object o : (JSONArray) s.get("mobs")) {
            JSONObject m = (JSONObject) o;
            String name = (String) m.get("name");
            mobs.put(name, new Mob(name, at(m.get("at"))));
        }
        JSONArray results = new JSONArray();
        for (Object o : (JSONArray) c.get("ops")) {
            JSONObject op = (JSONObject) o;
            W.trace = new JSONArray();
            JSONObject result = new JSONObject();
            try {
                result.put("result", step(op));
            } catch (RuntimeException e) {
                result.put("throws", e.getClass().getSimpleName());
            }
            result.put("trace", W.trace);
            result.put("crab", fields());
            results.add(result);
        }
        return results;
    }

    private static Entity who(Object name) {
        if (name == null) return null;
        if ("crab".equals(name)) return crab;
        return mobs.get(name);
    }

    private static AggressiveBehavior behavior() { return crab.getAggressiveHandler().getBehavior(); }

    @SuppressWarnings("unchecked")
    private static Object fields() throws Throwable {
        if (crab == null) return null;
        Field a = RockCrabNPC.class.getDeclaredField("aggressor");
        Field t = RockCrabNPC.class.getDeclaredField("target");
        a.setAccessible(true);
        t.setAccessible(true);
        JSONObject f = new JSONObject();
        f.put("id", crab.getId());
        f.put("aggressor", a.get(crab));
        Entity target = (Entity) t.get(crab);
        f.put("target", target == null ? null : target.name);
        return f;
    }

    @SuppressWarnings("unchecked")
    private static Object step(JSONObject op) throws Throwable {
        switch ((String) op.get("op")) {
            case "new":
                crab = new RockCrabNPC(((Number) op.get("id")).intValue(), at(op.get("at")));
                return crab.name;
            case "proto": {
                RockCrabNPC proto = new RockCrabNPC();
                JSONArray ids = new JSONArray();
                for (int id : proto.getIds()) ids.add(id);
                AbstractNPC made = proto.construct(((Number) op.get("id")).intValue(), at(op.get("at")));
                crab = (RockCrabNPC) made;
                JSONArray r = new JSONArray();
                r.add(ids);
                r.add(made.name);
                return r;
            }
            case "ignore":
                return behavior().ignoreCombatLevelDifference();
            case "select":
                return behavior().canSelectTarget(who(op.get("entity")), who(op.get("target")));
            case "attack":
                crab.onAttack(who(op.get("target")));
                return null;
            case "tick":
                crab.handleTickActions();
                return null;
            case "impact": {
                BattleState state = new BattleState(((Number) op.get("hit")).intValue());
                crab.sendImpact(state);
                return state.getEstimatedHit();
            }
            case "move":
                who(op.get("who")).moveTo(at(op.get("at")));
                return null;
            case "flags": {
                JSONObject f = (JSONObject) op.get("flags");
                for (Object k : f.keySet()) W.setFlag(who(op.get("who")).name, (String) k, (Boolean) f.get(k));
                return null;
            }
            default:
                throw new IllegalArgumentException("op");
        }
    }
}
