package oracle;

import content.minigame.vinesweeper.Vinesweeper;
import content.minigame.vinesweeper.VinesweeperNPC;
import core.game.component.Component;
import core.game.node.Node;
import core.game.node.entity.npc.NPC;
import core.game.node.entity.player.Player;
import core.game.node.item.Item;
import core.game.node.scenery.Scenery;
import core.game.world.map.Location;
import java.util.ArrayList;
import java.util.List;
import java.util.Random;
import java.util.TreeMap;
import kotlin.jvm.functions.Function1;
import kotlin.jvm.functions.Function2;
import kotlin.jvm.functions.Function3;
import kotlin.jvm.functions.Function6;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;
import org.json.simple.JSONValue;
import org.json.simple.parser.JSONParser;

/** Drives the farm's classes over the recording world for one case (in a fresh class loader). */
public final class Case {
    private static Vinesweeper farm;

    @SuppressWarnings("unchecked")
    public static String run(String line) throws Throwable {
        JSONObject c = (JSONObject) new JSONParser().parse(line);
        W.state = (JSONObject) new JSONParser().parse(((JSONObject) c.get("state")).toJSONString());
        // Collections.shuffle's generator, seeded for the case.
        java.lang.reflect.Field r = java.util.Collections.class.getDeclaredField("r");
        r.setAccessible(true);
        r.set(null, new Random(W.num(W.state.getOrDefault("shuffleSeed", 0))));
        // The declared NPCs: VinesweeperNPCs from the class's construct, in label order.
        VinesweeperNPC template = new VinesweeperNPC();
        for (Object k : new TreeMap<>(W.map(W.state, "npcs")).keySet()) {
            JSONObject n = (JSONObject) W.map(W.state, "npcs").get(k);
            W.nextLabel = (String) k;
            NPC npc = n.get("plain") != null ? new NPC(W.num(n.get("id")), W.toLoc(n.get("loc")))
                : (NPC) template.construct(W.num(n.get("id")), W.toLoc(n.get("loc")));
            W.npcs.put((String) k, npc);
        }
        // SEED_LOCS starts as declared.
        Object seeds = W.state.get("seeds");
        if (seeds != null) for (Object s : (JSONArray) seeds) Vinesweeper.Companion.getSEED_LOCS().add(W.toLoc(s));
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
            result.put("world", snapshot());
            results.add(result);
        }
        c.put("expected", results);
        return c.toJSONString();
    }

    @SuppressWarnings("unchecked")
    private static Object snapshot() throws Throwable {
        JSONObject s = new JSONObject();
        s.put("players", new JSONParser().parse(JSONValue.toJSONString(W.state.get("players"))));
        s.put("field", new JSONParser().parse(JSONValue.toJSONString(W.state.get("field"))));
        List<String> seeds = new ArrayList<>();
        for (Location l : Vinesweeper.Companion.getSEED_LOCS()) seeds.add(l.getX() + "," + l.getY() + "," + l.getZ());
        java.util.Collections.sort(seeds);
        JSONArray sa = new JSONArray();
        sa.addAll(seeds);
        s.put("seeds", sa);
        JSONObject dests = new JSONObject();
        for (String k : new TreeMap<>(W.npcs).keySet()) {
            NPC n = W.npcs.get(k);
            if (!(n instanceof VinesweeperNPC)) continue;
            JSONArray list = new JSONArray();
            for (Vinesweeper.SeedDestination d : ((VinesweeperNPC) n).getSeedDestinations()) {
                JSONArray a = new JSONArray();
                a.add(d.getPlayer().name);
                a.add(W.loc(d.getLoc()));
                a.add(d.getAlive());
                list.add(a);
            }
            dests.put(k, list);
        }
        s.put("destinations", dests);
        JSONArray live = new JSONArray();
        for (int i = 0; i < W.pulses.size(); i++) if (W.pulses.get(i) != null) live.add(i);
        s.put("pulses", live);
        return s;
    }

    private static Player player(JSONObject op) {
        String name = (String) op.getOrDefault("player", "a");
        return W.players.computeIfAbsent(name, Player::new);
    }

    private static int num(JSONObject op, String key) {
        return W.num(op.get(key));
    }

    private static Node node(JSONObject op) {
        if (op.get("npc") != null) return W.npcs.get((String) op.get("npc"));
        return new Scenery(num(op, "id"), W.toLoc(op.get("at")));
    }

    @SuppressWarnings("unchecked")
    private static Object op(JSONObject op) throws Throwable {
        String kind = (String) op.get("op");
        switch (kind) {
            case "init": {
                // The class scan: the listener's define calls.
                W.registrations = new JSONArray();
                farm = new Vinesweeper();
                farm.defineListeners();
                farm.defineInterfaceListeners();
                JSONArray borders = new JSONArray();
                borders.add(farm.defineAreaBorders().length);
                W.register("borders", borders);
                return W.registrations;
            }
            case "set": {
                JSONObject target = op.get("npc") != null ? W.map(W.map(W.state, "npcs"), (String) op.get("npc"))
                    : op.get("player") != null ? W.map(W.map(W.state, "players"), (String) op.get("player")) : W.state;
                target.put(op.get("key"), new JSONParser().parse(JSONValue.toJSONString(op.get("value"))));
                return null;
            }
            case "handle": {
                String type = (String) op.get("type");
                Node node = node(op);
                Object h = W.handlers.get(type + "|" + node.getId() + "|" + op.get("option"));
                if (h == null) return "unregistered";
                return ((Function2<Object, Object, Object>) h).invoke(player(op), node);
            }
            case "use": {
                Node node = node(op);
                Object h = W.handlers.get("use|" + num(op, "used") + "|" + node.getId());
                if (h == null) return "unregistered";
                return ((Function3<Object, Object, Object, Object>) h).invoke(player(op), new Item(num(op, "used"), 1), node);
            }
            case "iface": {
                Object h = W.ifaceOn.get(686);
                return ((Function6<Object, Object, Object, Object, Object, Object, Object>) h)
                    .invoke(player(op), new Component(686), num(op, "opcode"), num(op, "button"), -1, -1);
            }
            case "enter":
                farm.areaEnter(player(op));
                return null;
            case "leave":
                farm.areaLeave(player(op), (Boolean) op.get("logout"));
                return null;
            case "pulse": {
                int i = num(op, "index");
                core.game.system.task.Pulse p = W.pulses.get(i);
                if (p == null) return "finished";
                boolean done = p.pulse();
                if (done) W.pulses.set(i, null);
                return done;
            }
            case "dialogue": {
                core.game.dialogue.DialogueFile f = (core.game.dialogue.DialogueFile) W.dialogue;
                f.handle(0, W.num(op.getOrDefault("button", 0)));
                return f.getStage();
            }
            case "input": {
                Object h = W.input;
                if (h == null) return "none";
                W.input = null;
                ((Function1<Object, Object>) h).invoke(W.num(op.get("value")));
                return W.dialogue == null ? null : ((core.game.dialogue.DialogueFile) W.dialogue).getStage();
            }
            case "npcTick":
                W.npcs.get((String) op.get("npc")).handleTickActions();
                return null;
            case "dest":
                return W.loc(W.npcs.get((String) op.get("npc")).getMovementDestination());
            case "teleport":
                try {
                    Class.forName("content.minigame.vinesweeper.Vinesweeper$Companion$VinesweeperTeleport", true, Case.class.getClassLoader())
                        .getMethod("teleport", NPC.class, Player.class).invoke(null, W.npcs.get((String) op.get("npc")), player(op));
                } catch (java.lang.reflect.InvocationTargetException e) {
                    throw e.getCause();
                }
                return null;
            case "populate":
                Vinesweeper.Companion.populateSeeds();
                return null;
            default:
                throw new IllegalArgumentException(kind);
        }
    }
}
