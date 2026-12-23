package oracle;

import content.global.handlers.item.withnpc.RopeOnLadyKeli;
import content.region.desert.alkharid.dialogue.BorderGuardDialogue;
import content.region.desert.alkharid.quest.princealirescue.LadyKeliDialogue;
import content.region.desert.alkharid.quest.princealirescue.LadyKeliNPC;
import content.region.desert.alkharid.quest.princealirescue.PrinceAliRescuePlugin;
import content.region.desert.alkharid.quest.princealirescue.WigDyePlugin;
import content.region.desert.handlers.TollGateOptionPlugin;
import content.region.misthalin.draynor.dialogue.AggieDialogue;
import content.region.misthalin.draynor.dialogue.PrinceAliDialogue;
import core.game.dialogue.DialoguePlugin;
import core.game.interaction.NodeUsageEvent;
import core.game.interaction.OptionHandler;
import core.game.interaction.UseWithHandler;
import core.game.node.Node;
import core.game.node.entity.npc.AbstractNPC;
import core.game.node.entity.npc.NPC;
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

/** Drives the unmodified Prince Ali Rescue content classes over the recording world, one JSON case per line. */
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

    /**
     * DialogueInterpreter.open(key, args...): an NPC first argument is the dialogue's NPC (recorded, as the
     * original sets its dialogue player and resets its walk and pulses), no argument becomes the key; then the
     * registered plugin's new instance, opened (false when there is none or open fails).
     */
    public static boolean open(Player player, int key, Object... args) {
        W.emit("openDialogue", player.index, key);
        if (args.length > 0 && args[0] instanceof NPC) {
            W.emit("dialogueNpc", ((NPC) args[0]).who(), player.index);
        } else if (args.length < 1) {
            args = new Object[] { key };
        }
        DialoguePlugin plugin = W.registry.get(key);
        if (plugin == null) return false;
        DialoguePlugin dialogue = plugin.newInstance(player);
        W.dialogues.put(player.index, dialogue);
        if (dialogue == null || !dialogue.open(args)) {
            W.dialogues.remove(player.index);
            return false;
        }
        return true;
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
        if (e instanceof IndexOutOfBoundsException) return "Index";
        if (e instanceof ClassCastException) return "Cast";
        return e.getClass().getName();
    }

    /** A node of the op: {"scenery": [id, x, y, z]}, {"npc": index} (the state's NPCs), {"item": id} or null. */
    private static Object node(Object value) {
        if (value == null) return null;
        if (value instanceof Number) return ((Number) value).intValue();
        if (value instanceof String) return value;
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
            case "TollGateOptionPlugin": new TollGateOptionPlugin().newInstance(null); return;
            case "PrinceAliRescuePlugin": new PrinceAliRescuePlugin().newInstance(null); return;
            case "WigDyePlugin": new WigDyePlugin().newInstance(null); return;
            case "LadyKeliNPC": new LadyKeliNPC().newInstance(null); return;
            // ClassScanner's DIALOGUE branch: init().
            case "BorderGuardDialogue": new BorderGuardDialogue().init(); return;
            case "PrinceAliDialogue": new PrinceAliDialogue().init(); return;
            case "AggieDialogue": new AggieDialogue().init(); return;
            case "LadyKeliDialogue": new LadyKeliDialogue().init(); return;
            case "RopeOnLadyKeli": new RopeOnLadyKeli().defineListeners(); return;
            default: throw new IllegalArgumentException(name);
        }
    }

    /**
     * The scan's order: the scanned classes, then PrinceAliRescue.newInstance's definePlugins (LadyKeliDialogue,
     * LadyKeliNPC, PrinceAliRescuePlugin again, WigDyePlugin), then the listener.
     */
    static final String[] SCAN = { "TollGateOptionPlugin", "BorderGuardDialogue", "PrinceAliRescuePlugin",
            "PrinceAliDialogue", "AggieDialogue", "LadyKeliDialogue", "LadyKeliNPC", "PrinceAliRescuePlugin",
            "WigDyePlugin", "RopeOnLadyKeli" };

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
                    // A copy: the world changes it, never the op as written out.
                    JSONObject changes = (JSONObject) new JSONParser().parse(((JSONObject) op.get("state")).toJSONString());
                    Object who = op.get("player");
                    (who == null ? W.state : W.player(((Number) who).intValue())).putAll(changes);
                    return null;
                }
                case "option": {
                    Object handler = W.options.get(op.get("kind") + ":" + op.get("id") + ":option:" + op.get("option"));
                    if (handler == null) return "none";
                    return ((OptionHandler) handler).handle(player(op), (Node) node(op.get("node")), (String) op.get("option"));
                }
                case "destination": {
                    Object handler = W.options.get(op.get("kind") + ":" + op.get("id") + ":option:" + op.get("option"));
                    if (handler == null) return "none";
                    return W.loc(((OptionHandler) handler).getDestination(player(op), (Node) node(op.get("node"))));
                }
                case "use": {
                    Object handler = W.options.get("use:" + op.get("with") + ":0");
                    if (handler == null) return "none";
                    Item used = new Item(num(op, "used"));
                    Item with = new Item(num(op, "with"));
                    return ((UseWithHandler) handler).handle(new NodeUsageEvent(player(op), used, with));
                }
                case "useWith": {
                    int ordinal = core.game.interaction.IntType.valueOf((String) op.get("type")).ordinal();
                    kotlin.jvm.functions.Function3<Player, Node, Node, Boolean> handler =
                            W.handlers.get(ordinal + ":" + op.get("used") + ":" + op.get("with"));
                    if (handler == null) return "none";
                    return handler.invoke(player(op), new Item(num(op, "used")), (Node) node(op.get("node")));
                }
                case "open": {
                    List<Object> args = new ArrayList<>();
                    for (Object a : (JSONArray) op.get("args")) args.add(node(a));
                    return open(player(op), num(op, "key"), args.toArray());
                }
                case "dialogue": {
                    DialoguePlugin open = W.dialogues.get(player(op).index);
                    if (open == null) return "closed";
                    open.handle(((Number) op.getOrDefault("component", 0L)).intValue(), num(op, "button"));
                    return open.stage;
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
                case "keli": {
                    // LadyKeliNPC: construct(id, location), then the asked member of the constructed NPC.
                    AbstractNPC keli = new LadyKeliNPC().construct(num(op, "id"), W.location(op.get("at")));
                    String member = (String) op.get("member");
                    switch (member) {
                        case "hidden": return keli.isHidden(player(op));
                        case "walkRadius": return keli.getWalkRadius();
                        case "ids": {
                            JSONArray ids = new JSONArray();
                            for (int id : keli.getIds()) ids.add(id);
                            return ids;
                        }
                        case "id": return keli.getId();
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
