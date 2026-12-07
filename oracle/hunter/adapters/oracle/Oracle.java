package oracle;

import content.global.skill.hunter.HunterGear;
import content.global.skill.hunter.HunterManager;
import content.global.skill.hunter.HunterNPC;
import content.global.skill.hunter.HunterPlugin;
import content.global.skill.hunter.NetTrapSetting;
import content.global.skill.hunter.TrapHook;
import content.global.skill.hunter.TrapNode;
import content.global.skill.hunter.TrapSetting;
import content.global.skill.hunter.TrapWrapper;
import content.global.skill.hunter.Traps;
import core.game.event.TickEvent;
import core.game.interaction.NodeUsageEvent;
import core.game.node.Node;
import core.game.node.entity.npc.NPC;
import core.game.node.entity.player.Player;
import core.game.node.item.GroundItem;
import core.game.node.item.Item;
import core.game.node.scenery.Scenery;
import core.game.system.task.Pulse;
import core.game.world.map.Location;
import java.io.BufferedReader;
import java.io.InputStreamReader;
import java.io.PrintStream;
import java.lang.reflect.Method;
import java.nio.charset.StandardCharsets;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;
import org.json.simple.parser.JSONParser;

/** Drives the unmodified hunter sources over the recording world, one JSON case per line. */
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
    private static JSONArray run(JSONObject c) {
        // The trap hooks are the enum's own lists: a case starts with none.
        for (Traps t : Traps.values()) t.getHooks().clear();
        W.trace = null;
        W.reset((JSONObject) copy(c.get("state")));
        W.player = new Player();
        for (Object o : (JSONArray) W.state.get("objects")) {
            JSONObject s = (JSONObject) o;
            W.place(new Scenery(((Number) s.get("id")).intValue(), W.location(s.get("loc")), ((Number) s.get("rot")).intValue()));
        }
        for (Object o : (JSONArray) W.state.get("npcs")) {
            JSONObject n = (JSONObject) o;
            NPC npc = new HunterNPC().construct(((Number) n.get("id")).intValue(), W.location(n.get("loc")));
            W.npcs.add(npc);
        }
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
        W.trace = null;
        return results;
    }

    private static String failure(RuntimeException e) {
        if (e instanceof NullPointerException) return "Null";
        if (e instanceof IndexOutOfBoundsException) return "Index";
        if (e instanceof ClassCastException) return "Cast";
        if (e instanceof IllegalArgumentException) return "Argument";
        return e.getClass().getName();
    }

    private static int num(JSONObject op, String key) { return ((Number) op.get(key)).intValue(); }
    private static HunterManager manager() { return (HunterManager) W.player.getAttributes().peek("hunter-manager"); }
    private static Scenery scenery(JSONObject op) { return W.sceneries.get(num(op, "object")); }
    private static HunterNPC npc(JSONObject op) { return (HunterNPC) W.npcs.get(num(op, "npc")); }

    /** A node of an operation: an inventory item, a ground item or a scenery serial. */
    private static Node node(JSONObject op) {
        if (op.containsKey("item")) return new Item(num(op, "item"));
        if (op.containsKey("ground")) return new GroundItem(new Item(num(op, "ground")), W.location(op.get("at")), W.player);
        return scenery(op);
    }

    @SuppressWarnings("unchecked")
    private static JSONArray items(Item[] items) {
        JSONArray a = new JSONArray();
        for (Item i : items) { JSONArray p = new JSONArray(); p.add(i.getId()); p.add(i.getAmount()); a.add(p); }
        return a;
    }
    @SuppressWarnings("unchecked")
    private static JSONArray ints(int[] values) {
        JSONArray a = new JSONArray();
        for (int v : values) a.add(v);
        return a;
    }

    @SuppressWarnings("unchecked")
    private static Object table() {
        JSONArray all = new JSONArray();
        for (Traps t : Traps.values()) {
            TrapSetting s = t.getSettings();
            JSONObject row = new JSONObject();
            row.put("name", t.name());
            row.put("setting", s.getClass().getSimpleName());
            row.put("nodeIds", ints(s.getNodeIds()));
            row.put("items", items(s.getItems()));
            row.put("objectIds", ints(s.getObjectIds()));
            row.put("baitIds", ints(s.getBaitIds()));
            row.put("option", s.getOption());
            row.put("level", s.getLevel());
            row.put("failId", s.getFailId());
            row.put("setup", s.getSetupAnimation().getId());
            row.put("dismantle", s.getDismantleAnimation().getId());
            row.put("objectTrap", s.isObjectTrap());
            JSONArray nodes = new JSONArray();
            for (TrapNode n : t.getNodes()) {
                JSONObject r = new JSONObject();
                r.put("class", n.getClass().getName().replace("content.global.skill.hunter.", ""));
                r.put("npcIds", ints(n.getNpcIds()));
                r.put("level", n.getLevel());
                r.put("xp", W.bits(n.getExperience()));
                r.put("objectIds", ints(n.getObjectIds()));
                r.put("rewards", items(n.getRewards()));
                nodes.add(r);
            }
            row.put("nodes", nodes);
            all.add(row);
        }
        JSONArray nets = new JSONArray();
        for (NetTrapSetting.NetTrap n : NetTrapSetting.NetTrap.values()) {
            nets.add(ints(new int[] { n.getOriginal(), n.getBent(), n.getFailing(), n.getFailed(), n.getCatching(), n.getCaught(), n.getNet() }));
        }
        JSONObject out = new JSONObject();
        out.put("traps", all);
        out.put("nets", nets);
        out.put("npcIds", ints(new HunterNPC().getIds()));
        return out;
    }

    @SuppressWarnings("unchecked")
    private static Object wrappers() {
        JSONArray all = new JSONArray();
        HunterManager m = manager();
        if (m == null) return null;
        for (TrapWrapper w : m.getTraps()) {
            JSONObject r = new JSONObject();
            r.put("type", w.getType().name());
            r.put("object", w.getObject().serial);
            r.put("secondary", w.getSecondary() == null ? null : w.getSecondary().serial);
            r.put("original", w.getOriginalId());
            r.put("ticks", w.getTicks());
            r.put("busy", w.getBusyTicks());
            r.put("smoked", w.isSmoked());
            r.put("baited", w.isBaited());
            r.put("failed", w.isFailed());
            r.put("net", w.getNetType() == null ? null : w.getNetType().name());
            int reward = -1;
            TrapNode[] nodes = w.getType().getNodes();
            for (int i = 0; i < nodes.length; i++) if (nodes[i] == w.getReward()) reward = i;
            r.put("reward", reward);
            r.put("items", items(w.getItems().toArray(new Item[0])));
            JSONArray hook = new JSONArray();
            if (w.getHook() != null) for (Location l : w.getHook().getLocations()) hook.add(W.loc(l));
            r.put("hook", hook);
            all.add(r);
        }
        JSONArray hooks = new JSONArray();
        for (Traps t : Traps.values()) hooks.add(t.getHooks().size());
        JSONObject out = new JSONObject();
        out.put("wrappers", all);
        out.put("hooks", hooks);
        return out;
    }

    @SuppressWarnings("unchecked")
    private static Object step(JSONObject op) {
        String kind = (String) op.get("op");
        switch (kind) {
            case "table": return table();
            case "set":
                W.state.putAll((JSONObject) copy(op.get("state")));
                return null;
            case "tick":
                W.state.put("ticks", (long) (W.number("ticks") + num(op, "n")));
                return null;
            case "forNode": {
                Traps t = Traps.forNode(node(op));
                return t == null ? null : t.name();
            }
            case "getNode": {
                Object[] n = Traps.getNode(num(op, "id"));
                if (n == null) return null;
                JSONArray a = new JSONArray();
                a.add(((Traps) n[0]).name());
                a.add(java.util.Arrays.asList(((Traps) n[0]).getNodes()).indexOf(n[1]));
                return a;
            }
            case "gear": return W.bits(HunterGear.getChanceRate(W.player));
            case "limit": return manager().getMaximumTraps();
            case "login":
                new HunterManager().login(W.player);
                return null;
            case "logout":
                new HunterManager().logout(W.player);
                return null;
            case "process":
                manager().process(W.player, new TickEvent(W.number("ticks")));
                return null;
            case "create": {
                Node node = node(op);
                Traps.forNode(node).create(W.player, node);
                return null;
            }
            case "dismantle":
                Traps.forNode(scenery(op)).dismantle(W.player, scenery(op));
                return null;
            case "investigate":
                Traps.forNode(scenery(op)).investigate(W.player, scenery(op));
                return null;
            case "smoke":
                manager().getWrapper(scenery(op)).smoke();
                return null;
            case "bait":
                manager().getWrapper(scenery(op)).bait(new Item(num(op, "item")));
                return null;
            case "update":
                return W.pulse.update();
            case "stop":
                W.pulse.stop();
                return null;
            case "world": {
                JSONArray done = new JSONArray();
                for (Pulse p : new java.util.ArrayList<>(W.world)) {
                    boolean d = p.update();
                    if (d) W.world.remove(p);
                    done.add(d);
                }
                return done;
            }
            case "move": {
                HunterNPC n = npc(op);
                Location last = n.getLocation();
                n.setLocation(W.location(op.get("to")));
                n.updateLocation(last);
                return null;
            }
            case "destination":
                return W.loc((Location) call(npc(op), "getMovementDestination"));
            case "drops":
                npc(op).handleDrops(W.player, W.player);
                return null;
            case "npcTick":
                npc(op).tick();
                return null;
            case "npcImpact":
                npc(op).checkImpact(null);
                return null;
            case "wrappers": return wrappers();
            case "install": {
                // HunterPlugin.newInstance(null), as the class scan runs it, with every handler it registers.
                try {
                    new HunterPlugin().newInstance(null);
                } catch (Throwable e) {
                    throw new IllegalStateException(e);
                }
                return new JSONArray() {{ addAll(W.registered); }};
            }
            case "useIds": return ints(HunterPlugin.HuntingItemUseWithHandler.getIds());
            case "useWith": {
                // The used item first, the trap second (an item used on a scenery).
                NodeUsageEvent event = new NodeUsageEvent(W.player, 0, new Item(num(op, "item")), scenery(op));
                return new HunterPlugin.HuntingItemUseWithHandler().handle(event);
            }
            default:
                throw new IllegalStateException(kind);
        }
    }

    /** A protected member of the NPC (getMovementDestination). */
    private static Object call(Object target, String name) {
        try {
            Method m = target.getClass().getDeclaredMethod(name);
            m.setAccessible(true);
            return m.invoke(target);
        } catch (java.lang.reflect.InvocationTargetException e) {
            if (e.getCause() instanceof RuntimeException) throw (RuntimeException) e.getCause();
            throw new IllegalStateException(e);
        } catch (ReflectiveOperationException e) {
            throw new IllegalStateException(e);
        }
    }

    /** A deep copy through the JSON text, so a case never shares state. */
    private static Object copy(Object value) {
        try {
            return new JSONParser().parse(JSONObject.toJSONString(java.util.Collections.singletonMap("v", value)).replaceFirst("^\\{\"v\":", "").replaceFirst("\\}$", ""));
        } catch (org.json.simple.parser.ParseException e) {
            throw new IllegalStateException(e);
        }
    }
}
