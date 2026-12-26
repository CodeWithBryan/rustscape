package oracle;

import content.global.handlers.item.withitem.SeasonedSardinePlugin;
import content.global.handlers.item.withnpc.GCItemOnCat;
import content.global.handlers.scenery.DoogleLeafInteraction;
import content.region.misthalin.varrock.handlers.LumberYardCratePlugin;
import content.region.misthalin.varrock.quest.gertrude.FluffNPC;
import content.region.misthalin.varrock.quest.gertrude.LumberKittenNPC;
import core.game.interaction.NodeUsageEvent;
import core.game.interaction.OptionHandler;
import core.game.interaction.UseWithHandler;
import core.game.node.Node;
import core.game.node.entity.npc.AbstractNPC;
import core.game.node.entity.player.Player;
import core.game.node.item.Item;
import core.game.node.scenery.Scenery;
import core.game.system.task.Pulse;
import core.game.world.map.Location;
import java.io.BufferedReader;
import java.io.InputStreamReader;
import java.io.PrintStream;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.List;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;
import org.json.simple.parser.JSONParser;

/** Drives the unmodified Gertrude's Cat content classes over the recording world, one JSON case per line. */
public final class Oracle {
    public static void main(String[] args) throws Throwable {
        JSONParser parser = new JSONParser();
        // A pulse body that throws is printed by Pulse.update; the log is not part of the corpus.
        System.setErr(new PrintStream(java.io.OutputStream.nullOutputStream()));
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
    private static JSONArray run(JSONObject c) throws Exception {
        // A copy: "set" changes the world, never the case as written out.
        JSONObject state = (JSONObject) new JSONParser().parse(((JSONObject) c.get("state")).toJSONString());
        W.reset(state);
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
        if (e instanceof ClassCastException) return "Cast";
        return e.getClass().getName();
    }

    /** A node of the op: {"scenery": [id, x, y, z]}, {"npc": index} (the state's NPCs), {"item": id} or null. */
    private static Node node(Object value) {
        if (value == null) return null;
        JSONObject n = (JSONObject) value;
        if (n.containsKey("scenery")) {
            JSONArray s = (JSONArray) n.get("scenery");
            return new Scenery(((Number) s.get(0)).intValue(), Location.create(((Number) s.get(1)).intValue(), ((Number) s.get(2)).intValue(), ((Number) s.get(3)).intValue()));
        }
        if (n.containsKey("npc")) return W.npcs.get(((Number) n.get("npc")).intValue());
        if (n.containsKey("item")) return new Item(((Number) n.get("item")).intValue());
        throw new IllegalArgumentException(n.toJSONString());
    }

    private static Player player(JSONObject op) {
        return W.players.get(((Number) op.getOrDefault("player", 0L)).intValue());
    }

    private static int num(JSONObject op, String key) { return ((Number) op.get(key)).intValue(); }

    /** The class scan's registration of one class (ClassScanner.definePlugin, or the listener's defineListeners). */
    private static void define(String name) throws Throwable {
        switch (name) {
            case "GCItemOnCat": new GCItemOnCat().defineListeners(); return;
            case "LumberYardCratePlugin": new LumberYardCratePlugin().newInstance(null); return;
            case "FluffNPC": new FluffNPC().newInstance(null); return;
            case "LumberKittenNPC": new LumberKittenNPC().newInstance(null); return;
            case "SeasonedSardinePlugin": new SeasonedSardinePlugin().newInstance(null); return;
            case "DoogleLeafInteraction": new DoogleLeafInteraction().defineListeners(); return;
            default: throw new IllegalArgumentException(name);
        }
    }

    static final String[] SCAN = { "GCItemOnCat", "LumberYardCratePlugin", "FluffNPC", "LumberKittenNPC",
            "SeasonedSardinePlugin", "DoogleLeafInteraction" };

    @SuppressWarnings("unchecked")
    private static Object step(JSONObject op) {
        String kind = (String) op.get("op");
        try {
            switch (kind) {
                case "setup":
                    // Every class registered, the trace dropped (the "define" cases record it).
                    for (String name : SCAN) define(name);
                    W.trace = new JSONArray();
                    return null;
                case "define":
                    define((String) op.get("class"));
                    return null;
                case "set": {
                    JSONObject changes = (JSONObject) new JSONParser().parse(((JSONObject) op.get("state")).toJSONString());
                    Object who = op.get("player");
                    (who == null ? W.state : W.player(((Number) who).intValue())).putAll(changes);
                    return null;
                }
                case "option": {
                    Object handler = W.options.get(op.get("kind") + ":" + op.get("id") + ":option:" + op.get("option"));
                    if (handler == null) return "none";
                    return ((OptionHandler) handler).handle(player(op), node(op.get("node")), (String) op.get("option"));
                }
                case "use": {
                    Object handler = W.options.get("use:" + op.get("with") + ":0");
                    if (handler == null) return "none";
                    Item used = new Item(num(op, "used"), ((Number) op.getOrDefault("usedAmount", 1L)).intValue());
                    Item with = new Item(num(op, "with"), ((Number) op.getOrDefault("withAmount", 1L)).intValue());
                    return ((UseWithHandler) handler).handle(new NodeUsageEvent(player(op), used, with));
                }
                case "useWith": {
                    // InteractionListeners.run's NPC lookup: type, the used item's id, the NPC's id.
                    Node with = node(op.get("node"));
                    kotlin.jvm.functions.Function3<Player, Node, Node, Boolean> handler =
                            W.handlers.get("2:" + op.get("used") + ":" + with.getId());
                    if (handler == null) return "none";
                    return handler.invoke(player(op), new Item(num(op, "used")), with);
                }
                case "interact": {
                    Node target = node(op.get("node"));
                    kotlin.jvm.functions.Function3<Player, Node, Integer, Boolean> handler =
                            W.interactions.get("1:" + target.getId() + ":" + op.get("option"));
                    if (handler == null) return "none";
                    return handler.invoke(player(op), target, ((Number) op.getOrDefault("state", 0L)).intValue());
                }
                case "pulses": {
                    // Pulser rounds: every pending pulse's update, in submission order; a pulse submitted during
                    // a round runs from the next one. The result is each round's list of finished flags.
                    JSONArray rounds = new JSONArray();
                    int n = ((Number) op.getOrDefault("rounds", 1L)).intValue();
                    for (int r = 0; r < n; r++) {
                        JSONArray done = new JSONArray();
                        List<Pulse> pending = new ArrayList<>(W.pulses);
                        for (Pulse pulse : pending) {
                            boolean finished = pulse.update();
                            boolean gone = finished || !pulse.isRunning();
                            done.add(gone);
                            if (gone) W.pulses.remove(pulse);
                        }
                        rounds.add(done);
                    }
                    return rounds;
                }
                case "fluff": {
                    // FluffNPC: construct(id, location), then isHidden(player).
                    AbstractNPC fluff = new FluffNPC().construct(num(op, "id"), W.location(op.get("at")));
                    return fluff.isHidden(player(op));
                }
                case "kitten": {
                    // LumberKittenNPC: the case's kitten, constructed by the first op that names it.
                    String member = (String) op.get("member");
                    if (member.equals("construct")) {
                        W.kitten = new LumberKittenNPC().construct(num(op, "id"), W.location(op.get("at")));
                        return null;
                    }
                    switch (member) {
                        case "init": W.kitten.init(); return null;
                        case "tick": W.kitten.tick(); return null;
                        case "hidden": return W.kitten.isHidden(player(op));
                        case "ids": {
                            JSONArray ids = new JSONArray();
                            for (int id : W.kitten.getIds()) ids.add(id);
                            return ids;
                        }
                        default: throw new IllegalArgumentException(member);
                    }
                }
                default:
                    throw new IllegalArgumentException(kind);
            }
        } catch (RuntimeException e) {
            throw e;
        } catch (Throwable e) {
            throw new RuntimeException(e);
        }
    }
}
