package oracle;

import content.global.skill.smithing.smelting.Bar;
import content.minigame.blastfurnace.BFBeltOre;
import content.minigame.blastfurnace.BFOreContainer;
import content.minigame.blastfurnace.BFPlayerState;
import content.minigame.blastfurnace.BFTempEntranceTimer;
import content.minigame.blastfurnace.BlastFurnace;
import content.minigame.blastfurnace.BlastFurnaceInterfaceListener;
import content.minigame.blastfurnace.BlastFurnaceListeners;
import content.minigame.blastfurnace.BlastState;
import content.region.misc.keldagrim.dialogue.BlastFurnaceForemanNPC;
import core.game.component.Component;
import core.game.dialogue.DialogueFile;
import core.game.node.Node;
import core.game.node.entity.player.Player;
import core.game.node.item.Item;
import core.game.node.scenery.Scenery;
import core.game.system.task.Pulse;
import core.game.world.map.Location;
import java.lang.reflect.Field;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import kotlin.jvm.functions.Function0;
import kotlin.jvm.functions.Function2;
import kotlin.jvm.functions.Function3;
import kotlin.jvm.functions.Function6;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;
import org.json.simple.parser.JSONParser;

/** Drives the furnace's classes over the recording world for one case (in a fresh class loader). */
public final class Case {
    private static final Map<String, Player> players = new HashMap<>();
    private static BlastFurnace furnace;
    private static BlastFurnaceForemanNPC foreman;
    private static BFOreContainer container = new BFOreContainer();
    private static BlastState state = new BlastState();
    private static final String[] STATE_FIELDS = {"disableBreaking", "forceBreaking", "potPipeBroken", "pumpPipeBroken", "beltBroken",
        "cogBroken", "ticksElapsed", "stoveTemp", "furnaceTemp", "cokeInStove"};

    @SuppressWarnings("unchecked")
    public static String run(String line) throws Throwable {
        JSONObject c = (JSONObject) new JSONParser().parse(line);
        W.state = (JSONObject) new JSONParser().parse(((JSONObject) c.get("state")).toJSONString());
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
            if (furnace != null) result.put("snap", snapshot());
            results.add(result);
        }
        c.put("expected", results);
        return c.toJSONString();
    }

    private static Player player(JSONObject op) {
        String name = (String) op.getOrDefault("player", "a");
        return players.computeIfAbsent(name, Player::new);
    }

    private static int num(JSONObject op, String key) {
        return W.num(op.get(key));
    }

    private static Bar bar(JSONObject op) {
        return Bar.valueOf((String) op.get("bar"));
    }

    @SuppressWarnings("unchecked")
    private static Object op(JSONObject op) throws Throwable {
        String kind = (String) op.get("op");
        if (op.containsKey("ticks")) W.state.put("ticks", op.get("ticks"));
        if (op.containsKey("pulseKind")) W.nextPulse = (String) op.get("pulseKind");
        BlastFurnace.Companion f = BlastFurnace.Companion;
        switch (kind) {
            case "init": {
                // The class scan: the MapArea/TickListener object and the two listeners' define calls.
                W.registrations = new JSONArray();
                furnace = new BlastFurnace();
                new BlastFurnaceListeners().defineListeners();
                new BlastFurnaceInterfaceListener().defineInterfaceListeners();
                return W.registrations;
            }
            case "set": {
                JSONObject p = W.player((String) op.getOrDefault("player", "a"));
                // A copy: the declared state changes later, the case's operation must not.
                p.put(op.get("key"), new JSONParser().parse(org.json.simple.JSONValue.toJSONString(op.get("value"))));
                return null;
            }
            case "furnace.set": {
                setField(f.getState(), (String) op.get("key"), op.get("value"));
                return null;
            }
            case "pumper":
                f.setPumper(op.get("player") == null ? null : player(op));
                return null;
            case "pedaler":
                f.setPedaler(op.get("player") == null ? null : player(op));
                return null;
            case "enter":
                furnace.areaEnter(player(op));
                return null;
            case "leave":
                furnace.areaLeave(player(op), (Boolean) op.getOrDefault("logout", false));
                return null;
            case "tick":
                furnace.tick();
                return null;
            case "save": {
                JSONObject save = new JSONObject();
                furnace.savePlayer(player(op), save);
                return save;
            }
            case "parse":
                furnace.parsePlayer(player(op), (JSONObject) op.get("data"));
                return null;
            case "placeAll":
                f.placeAllOre(player(op), num(op, "id"), (Boolean) op.get("account"));
                return null;
            case "addToBelt":
                f.addOreToBelt(player(op), num(op, "id"), num(op, "amount"));
                return null;
            case "process":
                return f.getPlayerState(player(op)).processOresIntoBars();
            case "claim":
                return f.getPlayerState(player(op)).claimBars(bar(op), num(op, "amount"));
            case "claimVarbits":
                f.getPlayerState(player(op)).setBarClaimVarbits();
                return null;
            case "cool":
                f.getPlayerState(player(op)).coolBars();
                return null;
            case "check":
                f.getPlayerState(player(op)).checkBars();
                return null;
            case "enterFurnace":
                f.enter(player(op), (Boolean) op.get("paid"));
                return null;
            case "timer":
                return new BFTempEntranceTimer().run(player(op));
            case "handle": {
                String type = (String) op.get("type");
                int id = num(op, "id");
                Object h = W.handlers.get(type + "|" + id + "|" + op.get("option"));
                if (h == null) return "unregistered";
                Node node;
                if (type.equals("ITEM")) {
                    Item item = new Item(id, 1);
                    item.slot = W.num(op.getOrDefault("slot", 0));
                    node = item;
                } else node = new Scenery(id, op.get("at") == null ? null : W.toLoc(op.get("at")));
                return ((Function2<Object, Object, Object>) h).invoke(player(op), node);
            }
            case "use": {
                Object h = W.handlers.get("use|" + num(op, "used") + "|" + num(op, "target"));
                if (h == null) return "unregistered";
                return ((Function3<Object, Object, Object, Object>) h).invoke(player(op), new Item(num(op, "used"), 1), new Scenery(num(op, "target"), null));
            }
            case "dest": {
                Object h = W.dests.get("SCENERY|" + num(op, "id"));
                return W.loc((Location) ((Function2<Object, Object, Object>) h).invoke(player(op), new Scenery(num(op, "id"), null)));
            }
            case "arrive": {
                Object cb = W.forceCallback;
                W.forceCallback = null;
                ((Function0<Object>) cb).invoke();
                return null;
            }
            case "pulse": {
                Object[] entry = W.pulses.get((String) op.get("kind"));
                Pulse pulse = (Pulse) entry[1];
                boolean done = pulse.pulse();
                if (done) pulse.stop();
                return done;
            }
            case "stop": {
                Object[] entry = W.pulses.get((String) op.get("kind"));
                ((Pulse) entry[1]).stop();
                return null;
            }
            case "dialogue": {
                DialogueFile file = (DialogueFile) W.dialogue;
                file.setStage(num(op, "stage"));
                file.handle(W.num(op.getOrDefault("component", 0)), num(op, "button"));
                return file.getStage();
            }
            case "iface.open": {
                Object h = W.ifaceOpen.get(num(op, "id"));
                return ((Function2<Object, Object, Object>) h).invoke(player(op), new Component(num(op, "id")));
            }
            case "iface.close": {
                Object h = W.ifaceClose.get(num(op, "id"));
                return ((Function2<Object, Object, Object>) h).invoke(player(op), new Component(num(op, "id")));
            }
            case "iface.button": {
                Object h = W.ifaceOn.get(num(op, "id"));
                return ((Function6<Object, Object, Object, Object, Object, Object, Object>) h)
                    .invoke(player(op), new Component(num(op, "id")), 155, num(op, "button"), -1, -1);
            }
            // The companion's pure helpers.
            case "fee":
                return f.getEntranceFee((Boolean) op.get("charos"), num(op, "level"));
            case "barFor": {
                Bar b = f.getBarForOreId(num(op, "id"), num(op, "coal"), num(op, "level"));
                return b == null ? null : b.name();
            }
            case "neededCoal":
                return f.getNeededCoal(bar(op));
            case "foreman.new": {
                // ClassScanner's NPC branch: the no-argument prototype, then construct(id, location).
                BlastFurnaceForemanNPC prototype = new BlastFurnaceForemanNPC(0, null);
                JSONArray ids = new JSONArray();
                for (int id : prototype.getIds()) ids.add(id);
                Object at = op.get("loc");
                foreman = (BlastFurnaceForemanNPC) prototype.construct(num(op, "id"), at == null ? null : W.toLoc(at));
                JSONArray out = new JSONArray();
                out.add(ids);
                out.add(foreman.name);
                out.add(foreman.getId());
                out.add(foreman.getLocation() == null ? null : W.loc(foreman.getLocation()));
                return out;
            }
            case "foreman.tick":
                foreman.handleTickActions();
                return null;
            case "npcFor":
                return f.getNpcForOre(num(op, "id"));
            case "inside":
                return BlastFurnace.Companion.insideBorders(player(op));
            // A BFOreContainer of the case's own.
            case "c.addOre":
                return container.addOre(num(op, "id"), num(op, "amount"));
            case "c.addCoal":
                return container.addCoal(num(op, "amount"));
            case "c.convert":
                return container.convertToBars(num(op, "level"));
            case "c.space":
                return container.getAvailableSpace(num(op, "id"), num(op, "level"));
            case "c.take": {
                Item item = container.takeBars(bar(op), num(op, "amount"));
                if (item == null) return null;
                JSONArray a = new JSONArray();
                a.add(item.getId());
                a.add(item.getAmount());
                return a;
            }
            case "c.amount":
                return container.getOreAmount(num(op, "id"));
            case "c.index":
                return container.indexOfOre(num(op, "id"));
            case "c.amounts": {
                JSONObject out = new JSONObject();
                for (Map.Entry<Integer, Integer> e : container.getOreAmounts().entrySet()) out.put(e.getKey().toString(), e.getValue());
                return out;
            }
            case "c.total":
                return container.getTotalBarAmount();
            case "c.has":
                return container.hasAnyOre();
            case "c.json":
                return container.toJson();
            case "c.fromJson":
                container = BFOreContainer.Companion.fromJson((JSONObject) op.get("data"));
                return container.toJson();
            // A BlastState of the case's own.
            case "s.tick":
                state.tick((Boolean) op.get("pumping"), (Boolean) op.get("pedaling"));
                return stateJson(state);
            case "s.coke":
                state.addCoke(num(op, "amount"));
                return stateJson(state);
            case "s.set":
                setField(state, (String) op.get("key"), op.get("value"));
                return stateJson(state);
            default:
                throw new IllegalArgumentException(kind);
        }
    }

    private static void setField(Object target, String name, Object value) throws Throwable {
        Field field = target.getClass().getDeclaredField(name);
        field.setAccessible(true);
        if (field.getType() == boolean.class) field.setBoolean(target, (Boolean) value);
        else field.setInt(target, W.num(value));
    }

    @SuppressWarnings("unchecked")
    private static JSONObject stateJson(BlastState s) throws Throwable {
        JSONObject out = new JSONObject();
        for (String name : STATE_FIELDS) {
            Field field = BlastState.class.getDeclaredField(name);
            field.setAccessible(true);
            out.put(name, field.get(s));
        }
        return out;
    }

    @SuppressWarnings("unchecked")
    private static JSONObject snapshot() throws Throwable {
        BlastFurnace.Companion f = BlastFurnace.Companion;
        JSONObject out = new JSONObject();
        out.put("state", stateJson(f.getState()));
        JSONArray names = new JSONArray();
        for (Player p : f.getPlayersInArea()) names.add(p.name);
        out.put("players", names);
        JSONObject states = new JSONObject();
        for (Map.Entry<Integer, BFPlayerState> e : f.getPlayerStates().entrySet()) {
            JSONObject s = new JSONObject();
            s.put("json", e.getValue().toJson());
            JSONArray npcs = new JSONArray();
            for (BFBeltOre ore : (List<BFBeltOre>) e.getValue().getOresOnBelt()) npcs.add(ore.getNpcInstance() == null ? null : ore.getNpcInstance().name);
            s.put("npcs", npcs);
            states.put(e.getKey().toString(), s);
        }
        out.put("states", states);
        out.put("pumper", f.getPumper() == null ? null : f.getPumper().name);
        out.put("pedaler", f.getPedaler() == null ? null : f.getPedaler().name);
        // Copies: the declared state changes after this operation.
        out.put("players.state", new JSONParser().parse(org.json.simple.JSONValue.toJSONString(W.state.get("players"))));
        out.put("scenery", new JSONParser().parse(org.json.simple.JSONValue.toJSONString(W.state.get("scenery"))));
        return out;
    }
}
