package oracle;

import content.region.misthalin.lumbridge.handlers.WallBeastBehavior;
import content.region.misthalin.lumbridge.handlers.WallBeastNTrigger;
import core.game.interaction.MovementPulse;
import core.game.node.entity.Entity;
import core.game.node.entity.npc.NPC;
import core.game.node.entity.player.Player;
import core.game.system.task.Pulse;
import core.game.world.map.Location;
import core.game.world.map.zone.ZoneBorders;
import core.game.world.repository.Repository;
import java.io.BufferedReader;
import java.io.InputStreamReader;
import java.io.PrintStream;
import java.nio.charset.StandardCharsets;
import java.util.TreeMap;
import kotlin.jvm.functions.Function1;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;
import org.json.simple.parser.JSONParser;

/** Drives WallBeastBehavior and WallBeastNTrigger over the recording world, one JSON case per line. */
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

    private static Entity node(Object key) {
        return key == null ? null : W.nodes.get((String) key);
    }

    private static int i(Object o) {
        return ((Number) o).intValue();
    }

    @SuppressWarnings("unchecked")
    private static JSONArray run(JSONObject c) throws Throwable {
        JSONObject state = (JSONObject) c.get("state");
        W.nodes.clear();
        W.queued.clear();
        Repository.getNpcs().clear();
        W.kints = new JSONArray();
        W.kints.addAll((JSONArray) state.get("kints"));
        JSONObject declared = (JSONObject) state.get("nodes");
        for (Object k : new TreeMap<>(declared).keySet()) {
            JSONObject n = (JSONObject) declared.get(k);
            String key = (String) k;
            Entity e;
            if ("player".equals(n.get("kind"))) {
                Player p = new Player(key);
                JSONArray worn = (JSONArray) n.get("equipment");
                if (worn != null) for (Object id : worn) p.equipment.add(i(id));
                e = p;
            } else {
                e = new NPC(key, i(n.get("id")));
            }
            JSONArray at = (JSONArray) n.get("location");
            if (at != null) e.oracleLocation = new Location(i(at.get(0)), i(at.get(1)), i(at.get(2)));
            Object pulse = n.get("pulse");
            if ("movement".equals(pulse)) e.getPulseManager().current = new MovementPulse(key);
            else if ("other".equals(pulse)) e.getPulseManager().current = new Pulse(key);
            W.nodes.put(key, e);
        }
        for (Object k : (JSONArray) state.get("repository")) Repository.getNpcs().add((NPC) node(k));
        WallBeastBehavior behavior = new WallBeastBehavior();
        WallBeastNTrigger trigger = new WallBeastNTrigger();
        JSONArray results = new JSONArray();
        for (Object o : (JSONArray) c.get("ops")) {
            JSONObject op = (JSONObject) o;
            W.trace = new JSONArray();
            JSONObject result = new JSONObject();
            try {
                String kind = (String) op.get("op");
                Object value = null;
                switch (kind) {
                    case "ids": {
                        JSONArray ids = new JSONArray();
                        for (int id : behavior.getIds()) ids.add(id);
                        value = ids;
                        break;
                    }
                    case "create":
                        behavior.onCreation((NPC) node(op.get("self")));
                        break;
                    case "death":
                        behavior.onDeathFinished((NPC) node(op.get("self")), node(op.get("killer")));
                        break;
                    case "borders": {
                        JSONArray all = new JSONArray();
                        for (ZoneBorders b : trigger.defineAreaBorders()) {
                            JSONArray row = new JSONArray();
                            row.add(b.southWestX);
                            row.add(b.southWestY);
                            row.add(b.northEastX);
                            row.add(b.northEastY);
                            all.add(row);
                        }
                        value = all;
                        break;
                    }
                    case "enter":
                        trigger.areaEnter(node(op.get("entity")));
                        break;
                    case "find": {
                        JSONArray at = (JSONArray) op.get("at");
                        NPC found = WallBeastNTrigger.Companion.findNearestNPC(
                            new Location(i(at.get(0)), i(at.get(1)), i(at.get(2))), i(op.get("id")));
                        value = W.key(found);
                        break;
                    }
                    case "helmet":
                        value = WallBeastNTrigger.Companion.isHelmetInEquipment((Player) node(op.get("player")));
                        break;
                    case "run": {
                        Object[] q = W.queued.get(i(op.get("index")));
                        value = ((Function1<Integer, Boolean>) q[1]).invoke(i(op.get("stage")));
                        break;
                    }
                    default:
                        throw new IllegalArgumentException(kind);
                }
                result.put("result", value);
            } catch (RuntimeException e) {
                result.put("throws", e instanceof NullPointerException ? "Null" : e.getClass().getName());
            }
            result.put("trace", W.trace);
            results.add(result);
        }
        return results;
    }
}
