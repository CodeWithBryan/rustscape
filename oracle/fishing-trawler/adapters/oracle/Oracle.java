package oracle;

import content.minigame.fishingtrawler.FishingTrawlerActivity;
import content.minigame.fishingtrawler.FishingTrawlerInteractionHandler;
import content.minigame.fishingtrawler.FishingTrawlerOverlay;
import content.minigame.fishingtrawler.FishingTrawlerSession;
import content.minigame.fishingtrawler.NetLootDialogue;
import content.minigame.fishingtrawler.NetRepairDialogue;
import content.minigame.fishingtrawler.TrawlerLoot;
import core.api.MapArea;
import core.game.activity.ActivityManager;
import core.game.dialogue.DialoguePlugin;
import core.game.node.Node;
import core.game.node.entity.npc.NPC;
import core.game.node.entity.player.Player;
import core.game.node.item.Item;
import core.game.node.scenery.Scenery;
import core.game.system.task.Pulse;
import core.game.world.GameWorld;
import core.game.world.map.Location;
import core.game.world.map.zone.MapZone;
import java.io.BufferedReader;
import java.io.InputStreamReader;
import java.io.PrintStream;
import java.lang.reflect.Field;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.List;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;
import org.json.simple.parser.JSONParser;

/**
 * Drives the unmodified Fishing Trawler classes over the recording world, one JSON case per line. The file-level
 * state of FishingTrawlerActivity.kt (waitingPlayers, sessions, nextStart, activity) is reset by reflection before each
 * case, as a fresh class load would leave it (nextStart from the case, else ticks + WAIT_TIME).
 *
 * Operations: `boot` (the scan: FishingTrawlerActivity and FishingTrawlerSession constructed as content interfaces
 * with their MapArea zones, FishingTrawlerInteractionHandler.defineListeners, then the Initializable
 * FishingTrawlerActivity's newInstance (ActivityManager.register, configure) and the two dialogue plugins registered
 * by id), `tick` (the tick count plus n), `pulse` (the index-th submitted world pulse's pulse()), `interact` (the
 * `on` handler under id, type and option with a player and a Scenery at `at` with `rot`, or an Item), `ppulse` (the
 * player's pulse run by pulseManager), `handle` (the player's open dialogue's handle), `logout` (the player's logout
 * listener by key), `add`/`remove` (the activity's addPlayer/removePlayer), `start` (ActivityPlugin.start), `session`
 * and `activity` (their state), `set` (a session field), `loot` (TrawlerLoot.getLoot), `reward`
 * (addLootAndMessage), `overlay` (FishingTrawlerOverlay.sendUpdate), `spawnHole`, `tickMurphy`, `repairNet`,
 * `repairHole`.
 */
public final class Oracle {
    private static final Class<?> KT;
    static {
        try {
            KT = Class.forName("content.minigame.fishingtrawler.FishingTrawlerActivityKt");
        } catch (ClassNotFoundException e) {
            throw new IllegalStateException(e);
        }
    }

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

    private static Object field(String name) throws Exception {
        Field f = KT.getDeclaredField(name);
        f.setAccessible(true);
        return f.get(null);
    }
    private static void setField(String name, Object value) throws Exception {
        Field f = KT.getDeclaredField(name);
        f.setAccessible(true);
        f.set(null, value);
    }

    @SuppressWarnings("unchecked")
    private static JSONArray run(JSONObject c) throws Exception {
        JSONObject s = (JSONObject) c.get("state");
        W.reset(s);
        GameWorld.ticks = W.ticks;
        ((List<?>) field("waitingPlayers")).clear();
        ((List<?>) field("sessions")).clear();
        int wait = (Integer) field("WAIT_TIME");
        setField("nextStart", s.get("nextStart") == null ? GameWorld.ticks + wait : ((Number) s.get("nextStart")).intValue());
        setField("activity", null);
        ActivityManager.ACTIVITIES.clear();
        MapArea.zoneMaps.clear();
        List<Player> players = new ArrayList<>();
        for (Object p : (JSONArray) s.get("players")) players.add(new Player((JSONObject) p));
        JSONArray results = new JSONArray();
        for (Object o : (JSONArray) c.get("ops")) {
            JSONObject op = (JSONObject) o;
            W.trace = new JSONArray();
            JSONObject result = new JSONObject();
            try {
                result.put("result", step(op, players));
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
        if (e instanceof java.util.NoSuchElementException) return "NoSuchElement";
        if (e instanceof kotlin.KotlinNullPointerException) return "Null";
        return e.getClass().getName() + ": " + e.getMessage();
    }

    private static int i(JSONObject op, String key) { return ((Number) op.get(key)).intValue(); }
    private static Location loc(Object o) {
        JSONArray a = (JSONArray) o;
        return new Location(((Number) a.get(0)).intValue(), ((Number) a.get(1)).intValue(), ((Number) a.get(2)).intValue());
    }
    private static Player who(JSONObject op, List<Player> players) {
        return players.get(op.get("player") == null ? 0 : i(op, "player"));
    }
    private static FishingTrawlerSession session(JSONObject op) throws Exception {
        List<FishingTrawlerSession> all = (List<FishingTrawlerSession>) field("sessions");
        return all.get(op.get("session") == null ? 0 : i(op, "session"));
    }
    private static FishingTrawlerActivity activity() {
        return (FishingTrawlerActivity) ActivityManager.getActivity("fishing trawler");
    }

    @SuppressWarnings("unchecked")
    private static JSONArray locs(List<Location> list) {
        JSONArray a = new JSONArray();
        for (Location l : list) a.add(W.loc(l));
        return a;
    }
    @SuppressWarnings("unchecked")
    private static JSONArray names(List<? extends core.game.node.entity.Entity> list) {
        JSONArray a = new JSONArray();
        for (core.game.node.entity.Entity e : list) a.add(e.name);
        return a;
    }

    @SuppressWarnings("unchecked")
    private static JSONObject snapshot(FishingTrawlerSession t) {
        JSONObject o = new JSONObject();
        o.put("serial", W.serial(t, "session"));
        o.put("players", names(t.getPlayers()));
        o.put("netRipped", t.getNetRipped());
        o.put("fish", t.getFishAmount());
        o.put("timeLeft", t.getTimeLeft());
        o.put("region", t.getRegion().getId());
        o.put("base", W.loc(t.getBase()));
        o.put("active", t.isActive());
        o.put("sank", t.getBoatSank());
        o.put("holes", locs(t.getHole_locations()));
        o.put("maxHoles", t.getMaxHoles());
        o.put("water", t.getWaterAmount());
        o.put("murphy", t.getMurphy() == null ? null : t.getMurphy().name);
        o.put("murphyLocations", locs(t.getMurphyLocations()));
        o.put("npcs", names(t.getNpcs()));
        o.put("inactive", t.getInactiveTicks());
        return o;
    }

    @SuppressWarnings("unchecked")
    private static Object step(JSONObject op, List<Player> players) throws Exception {
        switch ((String) op.get("op")) {
            case "boot": {
                // scan.contentInterfaces: the two MapAreas (their zones) and the listener, in scan order.
                FishingTrawlerActivity area = new FishingTrawlerActivity();
                MapArea.zoneMaps.put("FishingTrawlerActivityMapArea", new MapZone("FishingTrawlerActivityMapArea", true) { });
                new FishingTrawlerInteractionHandler().defineListeners();
                new FishingTrawlerSession(null);
                MapArea.zoneMaps.put("FishingTrawlerSessionMapArea", new MapZone("FishingTrawlerSessionMapArea", true) { });
                // scan.initializable: the activity's newInstance, then the two dialogue plugins.
                new FishingTrawlerActivity().newInstance(null);
                for (DialoguePlugin d : new DialoguePlugin[] { new NetLootDialogue(null), new NetRepairDialogue(null) }) {
                    for (int id : d.getIds()) W.dialogues.put(id, d);
                }
                return null;
            }
            case "tick":
                GameWorld.ticks += i(op, "n");
                return null;
            case "pulse": {
                int n = i(op, "index");
                if (n >= W.pulses.size()) return "none";
                return W.pulses.get(n).pulse();
            }
            case "interact": {
                String type = (String) op.get("type");
                Object h = W.handlers.get("on:" + i(op, "id") + ":" + type + ":" + ((String) op.get("option")).toLowerCase());
                if (h == null) return "none";
                Node node = "ITEM".equals(type) ? new Item(i(op, "id"))
                    : new Scenery(i(op, "id"), loc(op.get("at")), op.get("rot") == null ? 0 : i(op, "rot"));
                return ((kotlin.jvm.functions.Function2<Object, Object, Boolean>) h).invoke(who(op, players), node);
            }
            case "ppulse": {
                Player p = who(op, players);
                if (p.pulse == null) return "none";
                boolean done = p.pulse.pulse();
                if (done) p.pulse = null;
                return done;
            }
            case "handle": {
                Player p = who(op, players);
                DialoguePlugin d = p.getDialogueInterpreter().current;
                if (d == null) return "none";
                return d.handle(i(op, "iface"), i(op, "button"));
            }
            case "logout": {
                Player p = who(op, players);
                Object h = p.logout.get((String) op.get("key"));
                if (h == null) return "none";
                ((kotlin.jvm.functions.Function1<Object, Object>) h).invoke(p);
                return null;
            }
            case "add":
                activity().addPlayer(who(op, players));
                return null;
            case "remove":
                activity().removePlayer(who(op, players));
                return null;
            case "start":
                return activity().start(who(op, players), false);
            case "session": {
                List<FishingTrawlerSession> all = (List<FishingTrawlerSession>) field("sessions");
                int n = op.get("session") == null ? 0 : i(op, "session");
                if (op.get("of") != null) {
                    Object t = players.get(i(op, "of")).attributes.get("ft-session");
                    return t == null ? "none" : snapshot((FishingTrawlerSession) t);
                }
                return n < all.size() ? snapshot(all.get(n)) : "none";
            }
            case "activity": {
                JSONObject o = new JSONObject();
                o.put("waiting", names((List<Player>) field("waitingPlayers")));
                o.put("sessions", ((List<?>) field("sessions")).size());
                o.put("nextStart", field("nextStart"));
                return o;
            }
            case "set": {
                FishingTrawlerSession t = session(op);
                Object v = op.get("value");
                switch ((String) op.get("field")) {
                    case "water": t.setWaterAmount(((Number) v).intValue()); break;
                    case "fish": t.setFishAmount(((Number) v).intValue()); break;
                    case "timeLeft": t.setTimeLeft(((Number) v).intValue()); break;
                    case "netRipped": t.setNetRipped((Boolean) v); break;
                    case "maxHoles": t.setMaxHoles(((Number) v).intValue()); break;
                    case "sank": t.setBoatSank((Boolean) v); break;
                    default: throw new IllegalStateException("field " + op.get("field"));
                }
                return null;
            }
            case "loot": {
                JSONArray a = new JSONArray();
                for (Item it : TrawlerLoot.getLoot(i(op, "level"), i(op, "rolls"), (Boolean) op.get("skip"))) a.add(it.getId());
                return a;
            }
            case "reward":
                TrawlerLoot.addLootAndMessage(who(op, players), i(op, "level"), i(op, "rolls"), (Boolean) op.get("skip"));
                return null;
            case "overlay":
                FishingTrawlerOverlay.sendUpdate(who(op, players), i(op, "water"), (Boolean) op.get("ripped"), i(op, "fish"), i(op, "time"));
                return null;
            case "spawnHole":
                session(op).spawnHole();
                return null;
            case "tickMurphy":
                session(op).tickMurphy();
                return null;
            case "repairNet":
                session(op).repairNet(who(op, players));
                return null;
            case "repairHole":
                session(op).repairHole(who(op, players), new Scenery(i(op, "id"), loc(op.get("at")), i(op, "rot")));
                return null;
            default:
                throw new IllegalStateException("unknown op " + op.get("op"));
        }
    }
}
