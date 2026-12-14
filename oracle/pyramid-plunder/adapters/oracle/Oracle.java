package oracle;

import content.minigame.pyramidplunder.GuardianMummyDialogue;
import content.minigame.pyramidplunder.PlunderData;
import content.minigame.pyramidplunder.PlunderRoom;
import content.minigame.pyramidplunder.PyramidPlunderMinigame;
import core.game.dialogue.DialogueFile;
import core.game.dialogue.DialoguePlugin;
import core.game.node.Node;
import core.game.node.entity.npc.NPC;
import core.game.node.entity.player.Player;
import core.game.node.scenery.Scenery;
import core.game.system.task.Pulse;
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

/** Drives the unmodified Pyramid Plunder classes over the recording world, one JSON case per line. */
public final class Oracle {
    /** Thread.threadLocalRandomSeed, which Kotlin's Random.Default draws from (ThreadLocalRandom). */
    private static final sun.misc.Unsafe U;
    private static final long SEED;
    static {
        try {
            java.lang.reflect.Field f = sun.misc.Unsafe.class.getDeclaredField("theUnsafe");
            f.setAccessible(true);
            U = (sun.misc.Unsafe) f.get(null);
            SEED = U.objectFieldOffset(Thread.class.getDeclaredField("threadLocalRandomSeed"));
        } catch (ReflectiveOperationException e) {
            throw new ExceptionInInitializerError(e);
        }
    }
    /** The seed PlunderData's initialiser draws its first entrance with. */
    public static final long INIT_SEED = 20091;

    private static final PyramidPlunderMinigame MINIGAME = new PyramidPlunderMinigame();
    private static final Map<Integer, DialoguePlugin> PLUGINS = new HashMap<>();
    private static JSONArray registrations;
    private static JSONArray initTrace;
    private static int initEntrance;

    public static void main(String[] args) throws Throwable {
        JSONParser parser = new JSONParser();
        // PlunderData's initialiser (the guardian mummy and the first entrance), once, as the first tick makes it.
        java.util.concurrent.ThreadLocalRandom.current();
        U.putLong(Thread.currentThread(), SEED, INIT_SEED);
        W.reset((JSONObject) parser.parse("{\"players\":[]}"));
        W.trace = new JSONArray();
        initEntrance = PlunderData.INSTANCE.getCurrentEntrance();
        initTrace = W.trace;
        W.trace = new JSONArray();
        MINIGAME.defineListeners();
        registrations = W.trace;
        // The class scan's DialoguePlugin.init(): the plugin kept under its ids.
        DialoguePlugin mummy = new GuardianMummyDialogue(null);
        for (int id : mummy.getIds()) PLUGINS.put(id, mummy);
        DialoguePlugin tarik = new content.region.desert.sophanem.dialogue.TarikDialogue(null);
        for (int id : tarik.getIds()) PLUGINS.put(id, tarik);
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

    /** openDialogue(player, key): DialogueInterpreter.open(key) of the registered plugin. */
    public static void openKey(Player player, int key) {
        DialoguePlugin plugin = PLUGINS.get(key);
        if (plugin == null) return;
        DialoguePlugin dialogue = plugin.newInstance(player);
        W.dialogues.put(player.index, dialogue);
        if (!dialogue.open(key)) W.dialogues.remove(player.index);
    }

    /** openDialogue(player, file): EmptyPlugin's open, which handles (0, 0). */
    public static void openFile(Player player, DialogueFile file) {
        file.setPlayer(player);
        file.setInterpreter(player.getDialogueInterpreter());
        W.dialogues.put(player.index, file);
        file.handle(0, 0);
    }

    @SuppressWarnings("unchecked")
    private static void resetData(JSONObject plunder) {
        PlunderData data = PlunderData.INSTANCE;
        data.getPlayerLocations().clear();
        data.getPlayers().clear();
        data.getTimeLeft().clear();
        JSONArray doors = (JSONArray) plunder.get("doors");
        for (int i = 0; i < 8; i++) data.getDoors()[i] = ((Number) doors.get(i)).intValue();
        data.setCurrentEntrance(((Number) plunder.get("entrance")).intValue());
        // System.currentTimeMillis() against the next switch: due now, or not for this case.
        data.setNextEntranceSwitch(Boolean.TRUE.equals(plunder.get("switchDue")) ? 0L : Long.MAX_VALUE);
    }

    @SuppressWarnings("unchecked")
    private static JSONArray run(JSONObject c) throws Exception {
        // A copy: "set" changes the world, never the case as written out.
        JSONObject state = (JSONObject) new JSONParser().parse(((JSONObject) c.get("state")).toJSONString());
        W.reset(state);
        resetData((JSONObject) state.get("plunder"));
        U.putLong(Thread.currentThread(), SEED, ((Number) state.get("tlrSeed")).longValue());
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

    /** The op's node: a scenery [id, x, y, z] or an NPC [id, x, y, z] (made before the op's trace starts). */
    private static Node node(JSONObject op) {
        JSONArray n = (JSONArray) op.get("node");
        if (n == null) return null;
        int id = ((Number) n.get(0)).intValue();
        core.game.world.map.Location at = core.game.world.map.Location.create(((Number) n.get(1)).intValue(),
                ((Number) n.get(2)).intValue(), ((Number) n.get(3)).intValue());
        return "NPC".equals(op.get("type")) ? new NPC(id, at) : new Scenery(id, at);
    }

    private static Player player(JSONObject op) {
        return W.players.get(((Number) op.get("player")).intValue());
    }

    @SuppressWarnings("unchecked")
    private static Object step(JSONObject op, Node node) {
        String kind = (String) op.get("op");
        switch (kind) {
            case "init": {
                W.trace.addAll(initTrace);
                return initEntrance;
            }
            case "registrations":
                return registrations;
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
            case "tick":
                MINIGAME.tick();
                return null;
            case "pulses": {
                // One pulser round: every pending pulse's update, in submission order; a pulse submitted during the
                // round runs from the next one.
                JSONArray done = new JSONArray();
                List<Pulse> pending = new ArrayList<>(W.pulses);
                for (Pulse pulse : pending) {
                    boolean finished = pulse.update();
                    done.add(finished);
                    if (finished) W.pulses.remove(pulse);
                }
                return done;
            }
            case "logout":
                MINIGAME.logout(player(op));
                return null;
            case "join":
                PyramidPlunderMinigame.join(player(op));
                return null;
            case "place": {
                // Harness: the player registered in a room with the time left, without the room's teleport.
                Player p = player(op);
                PlunderData data = PlunderData.INSTANCE;
                data.getPlayers().add(p);
                data.getTimeLeft().put(p, ((Number) op.get("time")).intValue());
                data.getPlayerLocations().put(p, data.getRooms()[((Number) op.get("room")).intValue() - 1]);
                return null;
            }
            case "open": {
                core.api.ContentAPIKt.openDialogue(player(op), ((Number) op.get("key")).intValue());
                return null;
            }
            case "dialogue": {
                Object open = W.dialogues.get(player(op).index);
                int button = ((Number) op.get("button")).intValue();
                if (open == null) return "closed";
                if (open instanceof DialogueFile) {
                    ((DialogueFile) open).handle(0, button);
                    return ((DialogueFile) open).getStage();
                }
                DialoguePlugin plugin = (DialoguePlugin) open;
                plugin.handle(((Number) op.getOrDefault("component", 0)).intValue(), button);
                return plugin.stage;
            }
            case "data":
                return data();
            default:
                throw new IllegalArgumentException(kind);
        }
    }

    /** PlunderData's state: the lists and maps in their iteration order (players by index). */
    @SuppressWarnings("unchecked")
    private static JSONObject data() {
        PlunderData data = PlunderData.INSTANCE;
        JSONObject out = new JSONObject();
        JSONArray players = new JSONArray();
        for (Player p : data.getPlayers()) players.add(p.index);
        out.put("players", players);
        JSONArray rooms = new JSONArray();
        for (Map.Entry<Player, PlunderRoom> e : data.getPlayerLocations().entrySet()) {
            JSONArray row = new JSONArray();
            row.add(e.getKey().index); row.add(e.getValue().getRoom());
            rooms.add(row);
        }
        out.put("rooms", rooms);
        JSONArray time = new JSONArray();
        for (Map.Entry<Player, Integer> e : data.getTimeLeft().entrySet()) {
            JSONArray row = new JSONArray();
            row.add(e.getKey().index); row.add(e.getValue());
            time.add(row);
        }
        out.put("time", time);
        JSONArray doors = new JSONArray();
        for (Integer d : data.getDoors()) doors.add(d);
        out.put("doors", doors);
        out.put("entrance", data.getCurrentEntrance());
        out.put("switchDue", data.getNextEntranceSwitch() <= System.currentTimeMillis());
        return out;
    }
}
