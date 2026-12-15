package oracle;

import content.minigame.sorceress.DelMontyDialogue;
import content.minigame.sorceress.GardenObjectsPlugin;
import content.minigame.sorceress.SorcceresDialouge;
import content.minigame.sorceress.SorceressApprenticePlugin;
import content.minigame.sorceress.SorceressElementalNPC;
import core.game.dialogue.DialoguePlugin;
import core.game.interaction.NodeUsageEvent;
import core.game.interaction.OptionHandler;
import core.game.interaction.UseWithHandler;
import core.game.node.Node;
import core.game.node.entity.npc.NPC;
import core.game.node.entity.player.Player;
import core.game.node.item.Item;
import core.game.node.scenery.Scenery;
import core.game.system.task.Pulse;
import core.game.world.map.Direction;
import core.game.world.map.Location;
import java.io.BufferedReader;
import java.io.InputStreamReader;
import java.io.PrintStream;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.List;
import kotlin.Unit;
import kotlin.jvm.functions.Function1;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;
import org.json.simple.parser.JSONParser;

/** Drives the unmodified minigame/sorceress classes over the recording world, one JSON case per line. */
public final class Oracle {
    /** The elemental of the case ("elemental" makes it). */
    private static SorceressElementalNPC elemental;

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

    /** DialogueInterpreter.open(key, args...): the registered plugin's new instance, opened (null when open fails). */
    public static boolean open(Player player, int key, Object... args) {
        W.emit("openDialogue", player.index, key);
        if (args.length < 1) args = new Object[] { key };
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
        elemental = null;
        JSONArray results = new JSONArray();
        for (Object o : (JSONArray) c.get("ops")) {
            JSONObject op = (JSONObject) o;
            // The op's node is made outside every op's trace.
            W.trace = new JSONArray();
            Node node = node(op);
            W.trace = new JSONArray();
            JSONObject result = new JSONObject();
            try {
                result.put("result", step(op, node));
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

    /** The op's node: a scenery [id, x, y, z] or an NPC [id, x, y, z] ("npc": true). */
    private static Node node(JSONObject op) {
        JSONArray n = (JSONArray) op.get("node");
        if (n == null) return null;
        int id = ((Number) n.get(0)).intValue();
        Location at = Location.create(((Number) n.get(1)).intValue(), ((Number) n.get(2)).intValue(), ((Number) n.get(3)).intValue());
        return Boolean.TRUE.equals(op.get("npc")) ? new NPC(id, at) : new Scenery(id, at);
    }

    private static Player player(JSONObject op) {
        return W.players.get(((Number) op.getOrDefault("player", 0L)).intValue());
    }

    private static int num(JSONObject op, String key) { return ((Number) op.get(key)).intValue(); }

    /** The class scan's registration of one class of the package. */
    private static void define(String name) throws Throwable {
        switch (name) {
            case "GardenObjectsPlugin": new GardenObjectsPlugin().defineListeners(); return;
            case "SorceressApprenticePlugin": new SorceressApprenticePlugin().newInstance(null); return;
            case "SorceressElementalNPC": new SorceressElementalNPC().newInstance(null); return;
            // ClassScanner's DIALOGUE branch: init().
            case "DelMontyDialogue": new DelMontyDialogue().init(); return;
            case "SorcceresDialouge": new SorcceresDialouge().init(); return;
            case "OsmanDialogue": new GardenObjectsPlugin.OsmanDialogue().init(); return;
            default: throw new IllegalArgumentException(name);
        }
    }

    /** The scan's order of the package's classes. */
    static final String[] SCAN = { "GardenObjectsPlugin", "SorceressApprenticePlugin", "SorceressElementalNPC",
            "DelMontyDialogue", "SorcceresDialouge", "OsmanDialogue" };

    @SuppressWarnings("unchecked")
    private static Object step(JSONObject op, Node node) {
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
                    JSONObject changes = (JSONObject) op.get("state");
                    Object who = op.get("player");
                    (who == null ? W.state : W.player(((Number) who).intValue())).putAll(changes);
                    return null;
                }
                case "interact": {
                    String type = (String) op.get("type");
                    int ordinal = core.game.interaction.IntType.valueOf(type).ordinal();
                    String key = op.get("id") + ":" + ordinal + ":" + ((String) op.get("option")).toLowerCase();
                    kotlin.jvm.functions.Function2<Player, Node, Boolean> handler = W.handlers.get(key);
                    if (handler == null) return "none";
                    return handler.invoke(player(op), node);
                }
                case "option": {
                    Object handler = W.options.get(op.get("kind") + ":" + op.get("id") + ":option:" + op.get("option"));
                    if (handler == null) return "none";
                    return ((OptionHandler) handler).handle(player(op), node, (String) op.get("option"));
                }
                case "use": {
                    Object handler = W.options.get("use:" + op.get("with") + ":0");
                    if (handler == null) return "none";
                    Item used = new Item(num(op, "used"));
                    Item with = new Item(num(op, "with"));
                    return ((UseWithHandler) handler).handle(new NodeUsageEvent(player(op), used, with));
                }
                case "open": {
                    List<Object> args = new ArrayList<>();
                    for (Object a : (JSONArray) op.get("args")) {
                        if (a instanceof JSONObject) args.add(new NPC(((Number) ((JSONObject) a).get("npc")).intValue()));
                        else if (a instanceof Number) args.add(((Number) a).intValue());
                        else args.add(a);
                    }
                    return open(player(op), num(op, "key"), args.toArray());
                }
                case "dialogue": {
                    DialoguePlugin open = W.dialogues.get(player(op).index);
                    if (open == null) return "closed";
                    open.handle(((Number) op.getOrDefault("component", 0L)).intValue(), num(op, "button"));
                    return open.stage;
                }
                case "pulses": {
                    // One pulser round: every pending pulse's update, in submission order; a pulse submitted during
                    // the round runs from the next one.
                    JSONArray done = new JSONArray();
                    List<Pulse> pending = new ArrayList<>(W.pulses);
                    for (Pulse pulse : pending) {
                        boolean finished = pulse.update();
                        boolean gone = finished || !pulse.isRunning();
                        done.add(gone);
                        if (gone) W.pulses.remove(pulse);
                    }
                    return done;
                }
                case "logout": {
                    Player p = player(op);
                    for (Function1<Player, Unit> listener : new ArrayList<>(p.logoutListeners.values())) listener.invoke(p);
                    return null;
                }
                case "elemental": {
                    JSONArray at = (JSONArray) op.get("at");
                    elemental = (SorceressElementalNPC) new SorceressElementalNPC().construct(num(op, "id"),
                            at == null ? null : W.location(at));
                    elemental.configure();
                    return null;
                }
                case "place": {
                    Object d = op.get("direction");
                    elemental.place(W.location(op.get("at")), d == null ? null : Direction.valueOf((String) d));
                    return null;
                }
                case "tick":
                    elemental.tick();
                    return null;
                case "canTeleport":
                    return elemental.canTeleport(player(op));
                case "respawn":
                    return W.loc(elemental.getRespawnLocation());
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
