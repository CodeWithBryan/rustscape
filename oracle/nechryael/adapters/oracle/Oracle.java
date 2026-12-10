package oracle;

import content.global.skill.slayer.DeathspawnBehavior;
import content.global.skill.slayer.NechryaelBehavior;
import core.game.node.entity.Entity;
import core.game.node.entity.combat.BattleState;
import core.game.node.entity.combat.CombatStyle;
import core.game.node.entity.npc.NPC;
import core.game.node.entity.npc.NPCBehavior;
import core.game.node.entity.player.Player;
import core.game.world.GameWorld;
import core.game.world.map.Direction;
import core.game.world.map.Location;
import java.io.BufferedReader;
import java.io.InputStreamReader;
import java.io.PrintStream;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.Map;
import java.util.TreeMap;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;
import org.json.simple.parser.JSONParser;

/** Drives NechryaelBehavior and DeathspawnBehavior over the recording world, one JSON case per line. */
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

    private static Object value(Object v) {
        if (v instanceof Long) return ((Long) v).intValue();
        if (v instanceof String && ((String) v).startsWith("@")) return W.nodes.get(((String) v).substring(1));
        if (v instanceof JSONArray) {
            ArrayList<Object> list = new ArrayList<>();
            for (Object o : (JSONArray) v) list.add(value(o));
            return list;
        }
        return v;
    }

    @SuppressWarnings("unchecked")
    private static JSONArray run(JSONObject c) throws Throwable {
        JSONObject state = (JSONObject) c.get("state");
        W.nodes.clear();
        W.created.clear();
        W.rolls = new JSONArray();
        W.rolls.addAll((JSONArray) state.get("rolls"));
        GameWorld.setTicks(((Number) state.get("ticks")).intValue());
        JSONObject declared = (JSONObject) state.get("nodes");
        for (Object k : new TreeMap<>(declared).keySet()) {
            JSONObject n = (JSONObject) declared.get(k);
            String key = (String) k;
            Entity e;
            if ("player".equals(n.get("kind"))) {
                e = new Player(key);
            } else {
                NPC npc = new NPC(key, ((Number) n.get("id")).intValue());
                String b = (String) n.get("behavior");
                npc.oracleBehavior = "nechryael".equals(b) ? new NechryaelBehavior() : "deathspawn".equals(b) ? new DeathspawnBehavior() : new NPCBehavior();
                e = npc;
            }
            JSONArray at = (JSONArray) n.get("location");
            if (at != null) e.oracleLocation = new Location(((Number) at.get(0)).intValue(), ((Number) at.get(1)).intValue(), ((Number) at.get(2)).intValue());
            if (n.get("direction") != null) e.oracleDirection = Direction.valueOf((String) n.get("direction"));
            if (n.get("active") != null) e.oracleActive = (Boolean) n.get("active");
            if (n.get("dead") != null) e.dead = (Boolean) n.get("dead");
            W.nodes.put(key, e);
        }
        // Victims and attributes once every node exists.
        for (Object k : declared.keySet()) {
            JSONObject n = (JSONObject) declared.get(k);
            Entity e = W.nodes.get((String) k);
            e.victim = node(n.get("victim"));
            JSONObject attributes = (JSONObject) n.get("attributes");
            if (attributes != null) {
                for (Object a : attributes.keySet()) e.attributes.put((String) a, value(attributes.get(a)));
            }
        }
        NechryaelBehavior nechryael = new NechryaelBehavior();
        DeathspawnBehavior deathspawn = new DeathspawnBehavior();
        JSONArray results = new JSONArray();
        for (Object o : (JSONArray) c.get("ops")) {
            JSONObject op = (JSONObject) o;
            W.trace = new JSONArray();
            JSONObject result = new JSONObject();
            try {
                String kind = (String) op.get("op");
                NPC self = (NPC) node(op.get("self"));
                Object value = null;
                switch (kind) {
                    case "afterDamage":
                        nechryael.afterDamageReceived(self, node(op.get("attacker")), new BattleState());
                        break;
                    case "spawn":
                        nechryael.spawnDeathSpawn(self, (Player) node(op.get("player")));
                        break;
                    case "canSpawn":
                        value = nechryael.canSpawnDeathspawn(self);
                        break;
                    case "nechryaelIgnores":
                        value = nechryael.shouldIgnoreMultiRestrictions(self, node(op.get("victim")));
                        break;
                    case "created":
                        deathspawn.onCreation(self);
                        break;
                    case "removed":
                        deathspawn.onRemoval(self);
                        break;
                    case "tick":
                        value = deathspawn.tick(self);
                        break;
                    case "deathspawnIgnores":
                        value = deathspawn.shouldIgnoreMultiRestrictions(self, node(op.get("victim")));
                        break;
                    case "attackable":
                        value = deathspawn.canBeAttackedBy(self, node(op.get("attacker")), CombatStyle.MELEE, true);
                        break;
                    case "ticks":
                        GameWorld.setTicks(((Number) op.get("value")).intValue());
                        break;
                    case "set": {
                        Entity e = node(op.get("node"));
                        String field = (String) op.get("field");
                        if ("active".equals(field)) e.oracleActive = (Boolean) op.get("value");
                        else if ("dead".equals(field)) e.dead = (Boolean) op.get("value");
                        else if ("victim".equals(field)) e.victim = node(op.get("value"));
                        else throw new IllegalArgumentException(field);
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
            result.put("nodes", snapshot());
            results.add(result);
        }
        return results;
    }

    @SuppressWarnings("unchecked")
    private static JSONObject snapshot() {
        JSONObject out = new JSONObject();
        for (Map.Entry<String, Entity> e : W.nodes.entrySet()) {
            JSONObject attrs = new JSONObject();
            for (Map.Entry<String, Object> a : e.getValue().attributes.entrySet()) attrs.put(a.getKey(), W.render(a.getValue()));
            out.put(e.getKey(), attrs);
        }
        return out;
    }
}
