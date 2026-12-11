package oracle;

import content.minigame.mta.MTAShop;
import content.minigame.mta.MTAType;
import content.minigame.mta.MTAZone;
import content.minigame.mta.MageTrainingArenaPlugin;
import content.minigame.mta.impl.AlchemistZone;
import content.minigame.mta.impl.EnchantingZone;
import content.minigame.mta.impl.GraveyardZone;
import content.minigame.mta.impl.TelekineticZone;
import core.cache.def.impl.Handlers;
import core.game.component.Component;
import core.game.interaction.Option;
import core.game.interaction.OptionHandler;
import core.game.node.Node;
import core.game.node.entity.npc.NPC;
import core.game.node.entity.player.Player;
import core.game.node.entity.player.link.request.RequestType;
import core.game.node.item.GroundItem;
import core.game.node.item.Item;
import core.game.node.scenery.Scenery;
import core.game.system.task.Pulse;
import core.game.world.GameWorld;
import core.game.world.map.Location;
import core.game.world.map.zone.MapZone;
import java.lang.reflect.Field;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;
import org.json.simple.parser.JSONParser;

/** Drives the arena's classes over the recording world for one case (in a fresh class loader). */
public final class Case {
    private static final Map<String, Player> players = new HashMap<>();
    private static boolean registered;

    @SuppressWarnings("unchecked")
    public static String run(String line) throws Throwable {
        JSONObject c = (JSONObject) new JSONParser().parse(line);
        W.state = (JSONObject) new JSONParser().parse(((JSONObject) c.get("state")).toJSONString());
        Field r = java.util.Collections.class.getDeclaredField("r");
        r.setAccessible(true);
        r.set(null, new RecordingRandom(W.num(W.state, "shuffleSeed", 0)));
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
            if (registered) result.put("snap", snapshot());
            results.add(result);
        }
        r.set(null, null);
        c.put("expected", results);
        return c.toJSONString();
    }

    private static Player player(JSONObject op) {
        return players.computeIfAbsent((String) op.get("player"), Player::new);
    }
    private static int i(JSONObject o, String k) { return ((Number) o.get(k)).intValue(); }

    /** The node of an option: {kind, id, x, y, z, name, tag}. */
    private static Node node(JSONObject n) {
        int id = i(n, "id");
        Location l = n.get("x") == null ? null : new Location(i(n, "x"), i(n, "y"), i(n, "z"));
        String kind = (String) n.get("kind");
        switch (kind) {
            case "scenery": return new Scenery((String) n.get("tag"), id, l, (String) n.get("name"));
            case "npc": return new NPC((String) n.get("tag"), id, l);
            case "ground": return new GroundItem((String) n.get("tag"), id, l);
            case "item": return new Item(id);
            default: throw new IllegalArgumentException(kind);
        }
    }

    private static MapZone zone(JSONObject op, Player p) {
        switch ((String) op.get("zone")) {
            case "alch": return AlchemistZone.ZONE;
            case "ench": return EnchantingZone.ZONE;
            case "grave": return GraveyardZone.ZONE;
            case "tele": return (TelekineticZone) p.objects.get("tele-zone");
            case "telestatic": return MTAType.TELEKINETIC.getZone();
            default: throw new IllegalArgumentException((String) op.get("zone"));
        }
    }

    private static Pulse submitted(String cls) throws Exception {
        if (cls.equals("content.minigame.mta.impl.AlchemistZone$1")) return (Pulse) field(AlchemistZone.class, "PULSE", null);
        if (cls.equals("content.minigame.mta.impl.EnchantingZone$1")) return (Pulse) field(EnchantingZone.class, "PULSE", null);
        if (cls.equals("content.minigame.mta.impl.GraveyardZone$1")) return (Pulse) field(GraveyardZone.class, "PULSE", null);
        List<Pulse> all = GameWorld.SUBMITTED;
        for (int k = all.size() - 1; k >= 0; k--) if (all.get(k).getClass().getName().equals(cls)) return all.get(k);
        throw new IllegalStateException("no pulse " + cls);
    }

    private static Object field(Class<?> c, String name, Object on) throws Exception {
        Field f = c.getDeclaredField(name);
        f.setAccessible(true);
        return f.get(on);
    }

    @SuppressWarnings("unchecked")
    private static Object op(JSONObject op) throws Throwable {
        String kind = (String) op.get("op");
        switch (kind) {
            case "register": {
                MageTrainingArenaPlugin plugin = new MageTrainingArenaPlugin();
                plugin.newInstance(null);
                registered = true;
                return null;
            }
            case "handle":
                return ((OptionHandler) Handlers.handler).handle(player(op), node((JSONObject) op.get("node")), (String) op.get("option"));
            case "isWalk":
                return ((OptionHandler) Handlers.handler).isWalk(player(op), node((JSONObject) op.get("node")));
            case "destination": {
                Player p = player(op);
                Location l = ((OptionHandler) Handlers.handler).getDestination(p, node((JSONObject) op.get("node")));
                return l == null ? null : W.list(l.getX(), l.getY(), l.getZ());
            }
            case "enterType": MTAType.valueOf((String) op.get("type")).enter(player(op)); return null;
            case "exitType": MTAType.valueOf((String) op.get("type")).exit(player(op)); return null;
            case "enter": {
                if (op.get("npc") != null) return zone(op, null).enter(new NPC((String) op.get("npc"), 0, null));
                Player p = player(op);
                return zone(op, p).enter(p);
            }
            case "leave": { Player p = player(op); return zone(op, p).leave(p, (Boolean) op.get("logout")); }
            case "interact": {
                Player p = player(op);
                return zone(op, p).interact(p, node((JSONObject) op.get("node")), new Option((String) op.get("option")));
            }
            case "teleport": { Player p = player(op); return zone(op, p).teleport(p, i(op, "type"), null); }
            case "canRequest": { Player p = player(op); return zone(op, p).canRequest(RequestType.TRADE, p, null); }
            case "death": { Player p = player(op); return zone(op, p).death(p, null); }
            case "parseCommand": { Player p = player(op); return zone(op, p).parseCommand(p, (String) op.get("name"), new String[0]); }
            case "shop": {
                Player p = player(op);
                Component comp = (Component) field(MTAShop.class, "component", MageTrainingArenaPlugin.SHOP);
                return comp.plugin.handle(p, comp, i(op, "opcode"), 0, i(op, "slot"), -1);
            }
            case "closeShop": {
                Player p = player(op);
                Component comp = (Component) field(MTAShop.class, "component", MageTrainingArenaPlugin.SHOP);
                return comp.closeEvent.close(p, comp);
            }
            case "pulse": {
                Pulse pulse = submitted((String) op.get("class"));
                boolean done = pulse.pulse();
                if (done) pulse.stop();
                return done;
            }
            case "action": { Player p = player(op); p.actions.remove(0).handle(p, 1); return null; }
            case "respawnDelay": return EnchantingZone.ZONE.getRespawnPulse(null).getDelay();
            case "setUp": TelekineticZone.getZone(player(op)).setUp(); return null;
            case "moveStatue": TelekineticZone.getZone(player(op)).moveStatue(); return null;
            case "setStock": {
                Object container = field(MTAShop.class, "container", MageTrainingArenaPlugin.SHOP);
                ((core.game.container.Container) container).get(i(op, "slot")).setAmount(i(op, "amount"));
                return null;
            }
            case "set": W.player((String) op.get("player")).put(op.get("key"), copy(op.get("value"))); return null;
            case "setState": W.state.put(op.get("key"), op.get("value")); return null;
            default: throw new IllegalArgumentException(kind);
        }
    }

    /** A deep copy through the JSON text: the case's own op is never changed. */
    private static Object copy(Object v) throws Exception {
        return new JSONParser().parse(JSONArray.toJSONString(java.util.Collections.singletonList(v)).replaceFirst("^\\[", "").replaceFirst("\\]$", ""));
    }

    private static String tag(Object o) {
        if (o == null) return null;
        if (o instanceof NPC) return ((NPC) o).tag;
        if (o instanceof GroundItem) return ((GroundItem) o).tag;
        if (o instanceof Player) return ((Player) o).getName();
        return o.toString();
    }
    @SuppressWarnings("unchecked")
    private static JSONArray names(Object list) {
        JSONArray out = new JSONArray();
        for (Object o : (List<?>) list) out.add(tag(o));
        return out;
    }
    private static Object loc(Location l) { return l == null ? null : W.list(l.getX(), l.getY(), l.getZ()); }
    private static Object type(MapZone z) { MTAType t = ((MTAZone) z).getType(); return t == null ? null : t.name(); }

    @SuppressWarnings("unchecked")
    private static JSONObject snapshot() throws Exception {
        JSONObject s = new JSONObject();
        Object container = field(MTAShop.class, "container", MageTrainingArenaPlugin.SHOP);
        JSONArray stock = new JSONArray();
        for (Item it : ((core.game.container.Container) container).toArray()) stock.add(it == null ? -1 : it.getAmount());
        s.put("stock", stock);
        s.put("viewers", names(field(MTAShop.class, "viewers", MageTrainingArenaPlugin.SHOP)));
        s.put("types", W.list(type(MTAType.TELEKINETIC.getZone()), type(AlchemistZone.ZONE), type(EnchantingZone.ZONE), type(GraveyardZone.ZONE)));
        JSONObject alch = new JSONObject();
        alch.put("players", names(field(AlchemistZone.class, "PLAYERS", null)));
        alch.put("guardian", tag(field(AlchemistZone.class, "guardian", null)));
        alch.put("free", AlchemistZone.freeConvert == null ? null : AlchemistZone.freeConvert.name());
        JSONArray costs = new JSONArray();
        for (AlchemistZone.AlchemistItem it : AlchemistZone.AlchemistItem.values()) costs.add(it.getCost());
        alch.put("costs", costs);
        s.put("alch", alch);
        JSONObject ench = new JSONObject();
        ench.put("players", names(field(EnchantingZone.class, "PLAYERS", null)));
        ench.put("guardian", tag(field(EnchantingZone.class, "guardian", null)));
        ench.put("bonus", EnchantingZone.BONUS_SHAPE == null ? null : EnchantingZone.BONUS_SHAPE.name());
        JSONObject spawns = new JSONObject();
        for (Map.Entry<String, List<?>> e : ((Map<String, List<?>>) field(EnchantingZone.class, "DSPAWNS", null)).entrySet()) spawns.put(e.getKey(), names(e.getValue()));
        ench.put("spawns", spawns);
        s.put("ench", ench);
        s.put("grave", names(field(GraveyardZone.class, "PLAYERS", null)));
        JSONObject sessions = new JSONObject(), theatres = new JSONObject();
        for (Player p : players.values()) {
            Object session = p.objects.get("alchemist-session");
            if (session != null) sessions.put(p.getName(), field(session.getClass(), "indexer", session));
            Object z = p.objects.get("tele-zone");
            if (z != null) {
                TelekineticZone t = (TelekineticZone) z;
                JSONObject o = new JSONObject();
                JSONArray mazes = new JSONArray();
                for (Object m : (List<?>) field(TelekineticZone.class, "mazes", t)) mazes.add(((Enum<?>) m).ordinal());
                o.put("mazes", mazes);
                o.put("maze", t.getMaze() == null ? null : t.getMaze().ordinal());
                o.put("solved", t.getSolved());
                o.put("base", loc(t.getBase()));
                o.put("statue", tag(field(TelekineticZone.class, "statue", t)));
                o.put("guardian", tag(field(TelekineticZone.class, "guardian", t)));
                o.put("type", type(t));
                theatres.put(p.getName(), o);
            }
        }
        s.put("sessions", sessions);
        s.put("theatres", theatres);
        return s;
    }
}
