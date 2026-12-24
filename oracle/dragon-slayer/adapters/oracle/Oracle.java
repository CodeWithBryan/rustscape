package oracle;

import content.region.misthalin.varrock.quest.dragonslayer.CrandorMapPlugin;
import content.region.misthalin.varrock.quest.dragonslayer.DSListeners;
import content.region.misthalin.varrock.quest.dragonslayer.DSMagicDoorPlugin;
import content.region.misthalin.varrock.quest.dragonslayer.DragonSlayer;
import content.region.misthalin.varrock.quest.dragonslayer.DragonSlayerPlugin;
import content.region.misthalin.varrock.quest.dragonslayer.ElvargNPC;
import content.region.misthalin.varrock.quest.dragonslayer.MazeDemonNPC;
import content.region.misthalin.varrock.quest.dragonslayer.MazeGhostNPC;
import content.region.misthalin.varrock.quest.dragonslayer.MazeSkeletonNPC;
import content.region.misthalin.varrock.quest.dragonslayer.MazeZombieNPC;
import content.region.misthalin.varrock.quest.dragonslayer.MeldarMadNPC;
import content.region.misthalin.varrock.quest.dragonslayer.WormbrainNPC;
import content.region.misthalin.varrock.quest.dragonslayer.ZombieRatNPC;
import core.game.interaction.NodeUsageEvent;
import core.game.interaction.OptionHandler;
import core.game.interaction.UseWithHandler;
import core.game.node.Node;
import core.game.node.entity.Entity;
import core.game.node.entity.combat.CombatStyle;
import core.game.node.entity.npc.AbstractNPC;
import core.game.node.entity.player.Player;
import core.game.node.item.Item;
import core.game.node.scenery.Scenery;
import core.game.system.task.Pulse;
import core.game.world.map.Direction;
import java.io.BufferedReader;
import java.io.InputStreamReader;
import java.io.PrintStream;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;
import org.json.simple.parser.JSONParser;

/** Drives the unmodified Dragon Slayer content classes over the recording world, one JSON case per line. */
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

    /** The NPCs the driver constructed, by the op's "name". */
    private static final Map<String, AbstractNPC> made = new HashMap<>();

    @SuppressWarnings("unchecked")
    private static JSONArray run(JSONObject c) throws Exception {
        // A copy: the world changes it, never the case as written out.
        JSONObject state = (JSONObject) new JSONParser().parse(((JSONObject) c.get("state")).toJSONString());
        W.reset(state);
        made.clear();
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

    /** A node of the op: {"scenery": [id, x, y, z, rotation?]}, {"npc": index} (the state's NPCs), {"item": id}, {"made": name}. */
    private static Node node(Object value) {
        if (value == null) return null;
        JSONObject n = (JSONObject) value;
        if (n.containsKey("scenery")) {
            JSONArray s = (JSONArray) n.get("scenery");
            int rotation = s.size() > 4 ? ((Number) s.get(4)).intValue() : 0;
            return new Scenery(((Number) s.get(0)).intValue(), W.location(new JSONArray() {{ add(s.get(1)); add(s.get(2)); add(s.get(3)); }}), rotation);
        }
        if (n.containsKey("npc")) return W.npcs.get(((Number) n.get("npc")).intValue());
        if (n.containsKey("item")) return new Item(((Number) n.get("item")).intValue());
        if (n.containsKey("player")) return W.players.get(((Number) n.get("player")).intValue());
        if (n.containsKey("made")) return made.get((String) n.get("made"));
        throw new IllegalArgumentException(n.toJSONString());
    }

    private static Player player(JSONObject op) {
        return W.players.get(((Number) op.getOrDefault("player", 0L)).intValue());
    }

    private static int num(JSONObject op, String key) { return ((Number) op.get(key)).intValue(); }

    /** The class scan's registration of one class (ClassScanner.definePlugin, or the listener's defineListeners). */
    private static void define(String name) throws Throwable {
        switch (name) {
            case "CrandorMapPlugin": new CrandorMapPlugin().newInstance(null); return;
            case "DragonSlayerPlugin": new DragonSlayerPlugin().newInstance(null); return;
            case "DSMagicDoorPlugin": new DSMagicDoorPlugin().newInstance(null); return;
            case "MazeDemonNPC": new MazeDemonNPC().newInstance(null); return;
            case "MazeGhostNPC": new MazeGhostNPC().newInstance(null); return;
            case "MazeSkeletonNPC": new MazeSkeletonNPC().newInstance(null); return;
            case "MazeZombieNPC": new MazeZombieNPC().newInstance(null); return;
            case "MeldarMadNPC": new MeldarMadNPC().newInstance(null); return;
            case "WormbrainNPC": new WormbrainNPC().newInstance(null); return;
            case "ZombieRatNPC": new ZombieRatNPC().newInstance(null); return;
            case "ElvargNPC": new ElvargNPC().newInstance(null); return;
            case "DSListeners": new DSListeners().defineListeners(); return;
            case "DragonSlayer": new DragonSlayer().newInstance(null); return;
            default: throw new IllegalArgumentException(name);
        }
    }

    /** DragonSlayer.newInstance's plugins this corpus drives, in its order, then the listener. */
    static final String[] SCAN = { "CrandorMapPlugin", "DragonSlayerPlugin", "DSMagicDoorPlugin", "MazeDemonNPC",
            "MazeGhostNPC", "MazeSkeletonNPC", "MazeZombieNPC", "MeldarMadNPC", "WormbrainNPC", "ZombieRatNPC",
            "ElvargNPC", "DSListeners" };

    private static AbstractNPC prototype(String name) {
        switch (name) {
            case "MazeDemonNPC": return new MazeDemonNPC();
            case "MazeGhostNPC": return new MazeGhostNPC();
            case "MazeSkeletonNPC": return new MazeSkeletonNPC();
            case "MazeZombieNPC": return new MazeZombieNPC();
            case "MeldarMadNPC": return new MeldarMadNPC();
            case "WormbrainNPC": return new WormbrainNPC();
            case "ZombieRatNPC": return new ZombieRatNPC();
            case "ElvargNPC": return new ElvargNPC();
            default: throw new IllegalArgumentException(name);
        }
    }

    @SuppressWarnings("unchecked")
    private static JSONArray ints(int[] values) {
        JSONArray a = new JSONArray();
        for (int v : values) a.add(v);
        return a;
    }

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
                case "option": {
                    Object handler = W.options.get(op.get("kind") + ":" + op.get("id") + ":option:" + op.get("option"));
                    if (handler == null) return "none";
                    return ((OptionHandler) handler).handle(player(op), node(op.get("node")), (String) op.get("option"));
                }
                case "destination": {
                    Object handler = W.options.get(op.get("kind") + ":" + op.get("id") + ":option:" + op.get("option"));
                    if (handler == null) return "none";
                    return W.loc(((OptionHandler) handler).getDestination(player(op), node(op.get("node"))));
                }
                case "walk": {
                    Object handler = W.options.get(op.get("kind") + ":" + op.get("id") + ":option:" + op.get("option"));
                    if (handler == null) return "none";
                    JSONArray a = new JSONArray();
                    a.add(((OptionHandler) handler).isWalk());
                    a.add(((OptionHandler) handler).isWalk(player(op), node(op.get("node"))));
                    return a;
                }
                case "use": {
                    Object handler = W.options.get("use:" + op.get("with") + ":" + op.get("type"));
                    if (handler == null) return "none";
                    return ((UseWithHandler) handler).handle(new NodeUsageEvent(player(op), new Item(num(op, "used")), node(op.get("node"))));
                }
                case "useDestination": {
                    Object handler = W.options.get("use:" + op.get("with") + ":" + op.get("type"));
                    if (handler == null) return "none";
                    return W.loc(((UseWithHandler) handler).getDestination(player(op), node(op.get("node"))));
                }
                case "listener": {
                    kotlin.jvm.functions.Function2<Player, Node, Boolean> handler = W.listeners.get(op.get("type") + ":" + op.get("id") + ":" + op.get("option"));
                    if (handler == null) return "none";
                    return handler.invoke(player(op), node(op.get("node")));
                }
                case "listenerDestination": {
                    kotlin.jvm.functions.Function2<Entity, Node, core.game.world.map.Location> handler = W.destinations.get(op.get("type") + ":" + op.get("id") + ":" + op.get("option"));
                    if (handler == null) return "none";
                    return W.loc(handler.invoke(player(op), node(op.get("node"))));
                }
                case "magicDoor":
                    return DragonSlayer.handleMagicDoor(player(op), (Boolean) op.get("interaction"));
                case "construct": {
                    // The class's construct(id, location) from its prototype (the scan's instance).
                    AbstractNPC npc = prototype((String) op.get("class")).construct(num(op, "id"), W.location(op.get("at")));
                    Object d = op.get("direction");
                    if (d != null) npc.declareDirection(Direction.valueOf((String) d));
                    made.put((String) op.getOrDefault("name", "npc"), npc);
                    return npc.getId();
                }
                case "ids":
                    return ints(prototype((String) op.get("class")).getIds());
                case "npc": {
                    AbstractNPC npc = made.get((String) op.getOrDefault("name", "npc"));
                    String member = (String) op.get("member");
                    Entity killer = (Entity) node(op.get("killer"));
                    switch (member) {
                        case "finalizeDeath": npc.finalizeDeath(killer); return null;
                        case "commenceDeath": npc.commenceDeath(killer); return null;
                        case "init": npc.init(); return null;
                        case "tickActions": npc.handleTickActions(); return null;
                        case "attackable": {
                            Object s = op.get("style");
                            return npc.isAttackable(killer, s == null ? null : CombatStyle.valueOf((String) s), (Boolean) op.get("message"));
                        }
                        case "dragonfireProtection": return npc.getDragonfireProtection((Boolean) op.get("fire"));
                        case "rotation": return ((ElvargNPC) npc).getRotation();
                        default: throw new IllegalArgumentException(member);
                    }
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
                case "state": {
                    // The player's held items, saved Dragon Slayer data and stage as the world holds them now.
                    Player p = player(op);
                    JSONObject s = new JSONObject();
                    JSONObject declared = W.player(p.index);
                    s.put("inventory", declared.get("inventory") == null ? null : new JSONParser().parse(((JSONObject) declared.get("inventory")).toJSONString()));
                    s.put("ds", p.getSavedData().getQuestData().snapshot());
                    s.put("planks", declared.getOrDefault("planks", 0L));
                    s.put("questStage", declared.getOrDefault("questStage", 0L));
                    return s;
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
