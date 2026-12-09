package oracle;

import content.global.skill.hunter.FalconryActivityPlugin;
import content.global.skill.hunter.falconry.FalconCatch;
import content.global.skill.hunter.implings.Impling;
import content.global.skill.hunter.implings.ImplingBehavior;
import content.global.skill.hunter.implings.ImplingController;
import content.global.skill.hunter.implings.ImplingSpawnLocations;
import content.global.skill.hunter.implings.ImplingSpawnTypes;
import content.global.skill.hunter.implings.ImplingSpawner;
import content.global.skill.hunter.implings.ImplingSpawnerBehavior;
import core.game.node.entity.npc.NPCBehavior;
import content.global.skill.hunter.falconry.PiscFalconryListener;
import core.game.activity.ActivityManager;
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
import content.global.skill.hunter.bnet.BNetNode;
import content.global.skill.hunter.bnet.BNetTypes;
import content.global.skill.hunter.bnet.ImplingNode;
import content.global.handlers.item.ImplingJarListener;
import content.global.handlers.item.ImplingLoot;
import core.api.utils.WeightedItem;
import core.game.node.item.ChanceItem;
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
        ActivityManager.ACTIVITIES.clear();
        NPCBehavior.clear();
        ImplingController.Companion.setNextCycle(0);
        ImplingController.Companion.getActiveImplings().clear();
        W.trace = null;
        W.reset((JSONObject) copy(c.get("state")));
        W.player = new Player();
        puroReset();
        if (W.flag("puro")) {
            // The class scan registered ImpDefenderBehavior before any NPC was made.
            content.minigame.puropuro.ImpDefenderBehavior defender = new content.minigame.puropuro.ImpDefenderBehavior();
            NPCBehavior.register(defender.getIds(), defender);
        }
        if (W.flag("implings")) {
            // The class scan registered the impling behaviours before any NPC was made.
            ImplingBehavior impling = new ImplingBehavior();
            NPCBehavior.register(impling.getIds(), impling);
            ImplingSpawnerBehavior spawner = new ImplingSpawnerBehavior();
            NPCBehavior.register(spawner.getIds(), spawner);
        }
        for (Object o : (JSONArray) W.state.get("objects")) {
            JSONObject s = (JSONObject) o;
            W.place(new Scenery(((Number) s.get("id")).intValue(), W.location(s.get("loc")), ((Number) s.get("rot")).intValue()));
        }
        for (Object o : (JSONArray) W.state.get("npcs")) {
            JSONObject n = (JSONObject) o;
            int id = ((Number) n.get("id")).intValue();
            // A netted NPC (butterflies, implings) is a plain NPC: HunterNPC is the trap NPCs' class.
            NPC npc = Traps.getNode(id) == null ? new NPC(id, W.location(n.get("loc"))) : new HunterNPC().construct(id, W.location(n.get("loc")));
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

    /** The PuroPuroPlugin a case defined. */
    private static content.minigame.puropuro.PuroPuroPlugin puro;

    /** The Puro-Puro classes' statics back to their class-initialised state (the JVM runs every case). */
    @SuppressWarnings("unchecked")
    private static void puroReset() {
        puro = null;
        try {
            java.lang.reflect.Field wheat = content.minigame.puropuro.PuroPuroPlugin.class.getDeclaredField("WHEAT");
            wheat.setAccessible(true);
            ((java.util.List<Object>) wheat.get(null)).clear();
            java.lang.reflect.Field pulse = content.minigame.puropuro.PuroPuroPlugin.class.getDeclaredField("PULSE");
            pulse.setAccessible(true);
            Pulse p = (Pulse) pulse.get(null);
            p.running = true;
            p.setTicksPassed(0);
        } catch (ReflectiveOperationException e) {
            throw new IllegalStateException(e);
        }
        content.minigame.puropuro.CropCircleController.Companion.setCurrentLocName("");
        content.minigame.puropuro.CropCircleController.Companion.setNextCircle(0);
        content.minigame.puropuro.CropCircleController.Companion.getActiveObjects().clear();
    }

    private static Object field(Object o, String name) {
        try {
            java.lang.reflect.Field f = o.getClass().getDeclaredField(name);
            f.setAccessible(true);
            return f.get(o);
        } catch (ReflectiveOperationException e) {
            throw new IllegalStateException(e);
        }
    }

    /** The wheat sets' state: next wilt, busy ticks, removed, the objects' serials; then PULSE's running flag. */
    @SuppressWarnings("unchecked")
    private static JSONObject wheat() {
        JSONArray sets = new JSONArray();
        try {
            java.lang.reflect.Field wheat = content.minigame.puropuro.PuroPuroPlugin.class.getDeclaredField("WHEAT");
            wheat.setAccessible(true);
            for (Object o : (java.util.List<Object>) wheat.get(null)) {
                JSONArray row = new JSONArray();
                row.add(field(o, "nextWhilt")); row.add(field(o, "busyTicks")); row.add(field(o, "removed")); row.add(field(o, "rot"));
                for (Scenery sc : (Scenery[]) field(o, "objects")) row.add(sc == null ? null : sc.serial);
                sets.add(row);
            }
            java.lang.reflect.Field pulse = content.minigame.puropuro.PuroPuroPlugin.class.getDeclaredField("PULSE");
            pulse.setAccessible(true);
            JSONObject out = new JSONObject();
            out.put("sets", sets);
            out.put("running", ((Pulse) pulse.get(null)).isRunning());
            return out;
        } catch (ReflectiveOperationException e) {
            throw new IllegalStateException(e);
        }
    }

    @SuppressWarnings("unchecked")
    private static JSONObject crop(Object result) {
        JSONObject out = new JSONObject();
        out.put("result", W.json(result));
        out.put("name", content.minigame.puropuro.CropCircleController.Companion.getCurrentLocName());
        out.put("next", content.minigame.puropuro.CropCircleController.Companion.getNextCircle());
        JSONArray active = new JSONArray();
        for (Scenery sc : content.minigame.puropuro.CropCircleController.Companion.getActiveObjects()) active.add(sc.serial);
        out.put("active", active);
        return out;
    }

    /** An operation's Puro-Puro node: the case NPC "npc", an item "item" (with its "charge"), or the scenery serial "object". */
    private static Node puroNode(JSONObject op) {
        if (op.containsKey("npc")) return W.npcs.get(num(op, "npc"));
        if (op.containsKey("item")) return new Item(num(op, "item"), 1, op.containsKey("charge") ? num(op, "charge") : 1000);
        return scenery(op);
    }

    /** The player, or the case's NPC "npc". */
    private static core.game.node.entity.Entity entity(JSONObject op) {
        return op.get("npc") == null ? W.player : W.npcs.get(num(op, "npc"));
    }

    @SuppressWarnings("unchecked")
    private static JSONArray falconTable() {
        JSONArray all = new JSONArray();
        for (FalconCatch c : FalconCatch.values()) {
            JSONArray row = new JSONArray();
            row.add(c.name()); row.add(c.getNpc()); row.add(c.getLevel()); row.add(W.bits(c.getExperience()));
            row.add(c.getItem().getId()); row.add(c.getItem().getAmount());
            FalconCatch byItem = FalconCatch.forItem(c.getItem());
            row.add(byItem == null ? null : byItem.name());
            all.add(row);
        }
        return all;
    }

    @SuppressWarnings("unchecked")
    private static JSONObject implState(Object result) {
        JSONObject st = new JSONObject();
        st.put("result", W.json(result));
        st.put("cycle", ImplingController.Companion.getNextCycle());
        JSONArray active = new JSONArray();
        for (NPC n : ImplingController.Companion.getActiveImplings()) active.add(W.label(n));
        st.put("active", active);
        return st;
    }

    @SuppressWarnings("unchecked")
    private static JSONArray implTables() {
        JSONArray all = new JSONArray();
        for (Impling i : Impling.values()) { JSONArray row = new JSONArray(); row.add(i.name()); row.add(i.getNpcId()); row.add(i.getPuroId()); all.add(row); }
        for (ImplingSpawner sp : ImplingSpawner.values()) {
            JSONArray row = new JSONArray(); row.add(sp.name()); row.add(sp.getNpcId());
            for (kotlin.Pair<? extends Impling, ? extends Double> p : sp.getTable()) { row.add(p.getFirst() == null ? null : p.getFirst().name()); row.add(W.bits(p.getSecond())); }
            row.add(W.bits(sp.getTable().getTotalWeight()));
            ImplingSpawner byId = ImplingSpawner.Companion.forId(sp.getNpcId());
            row.add(byId == null ? null : byId.name());
            all.add(row);
        }
        for (ImplingSpawnTypes t : ImplingSpawnTypes.values()) {
            JSONArray row = new JSONArray(); row.add(t.name()); row.add(t.getSpawnRolls());
            for (kotlin.Pair<? extends ImplingSpawner, ? extends Double> p : t.getTable()) { row.add(p.getFirst() == null ? null : p.getFirst().name()); row.add(W.bits(p.getSecond())); }
            all.add(row);
        }
        for (ImplingSpawnLocations l : ImplingSpawnLocations.values()) {
            JSONArray row = new JSONArray(); row.add(l.name()); row.add(l.getType().name());
            for (Location at : l.getLocations()) row.add(W.loc(at));
            all.add(row);
        }
        JSONArray ids = new JSONArray();
        for (int id : Impling.Companion.getIds()) ids.add(id);
        all.add(ids);
        JSONArray spawners = new JSONArray();
        for (int id : ImplingSpawner.Companion.getIds()) spawners.add(id);
        all.add(spawners);
        return all;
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
    private static Object bnetTable() {
        JSONArray all = new JSONArray();
        for (BNetTypes t : BNetTypes.values()) {
            BNetNode n = t.getNode();
            JSONObject row = new JSONObject();
            row.put("name", t.name());
            row.put("class", n.getClass().getSimpleName());
            row.put("npcs", ints(n.getNpcs()));
            row.put("levels", ints(n.getLevels()));
            JSONArray xp = new JSONArray();
            for (double d : n.getExperiences()) xp.add(W.bits(d));
            row.put("xp", xp);
            JSONArray gfx = null;
            if (n.getGraphics() != null) { gfx = new JSONArray(); for (core.game.world.update.flag.context.Graphics g : n.getGraphics()) gfx.add(g.getId()); }
            row.put("graphics", gfx);
            row.put("reward", items(new Item[] { n.getReward() }));
            if (n instanceof ImplingNode) {
                ImplingNode imp = (ImplingNode) n;
                row.put("respawn", imp.getRespawnTime());
                JSONArray loot = new JSONArray();
                for (ChanceItem c : imp.getLoot()) {
                    JSONArray e = new JSONArray();
                    e.add(c.getId()); e.add(c.getAmount()); e.add(W.bits(c.getChanceRate()));
                    loot.add(e);
                }
                row.put("loot", loot);
            }
            all.add(row);
        }
        JSONArray implings = new JSONArray();
        for (ImplingNode imp : BNetTypes.getImplings()) implings.add(java.util.Arrays.asList(BNetTypes.values()).stream().filter(t -> t.getNode() == imp).findFirst().get().name());
        JSONObject out = new JSONObject();
        out.put("types", all);
        out.put("implings", implings);
        return out;
    }

    @SuppressWarnings("unchecked")
    private static Object jarTables() {
        JSONArray all = new JSONArray();
        for (ImplingLoot l : ImplingLoot.values()) {
            JSONObject row = new JSONObject();
            row.put("name", l.name());
            row.put("jar", l.getJarId());
            JSONArray entries = new JSONArray();
            for (WeightedItem w : l.getTable().getEntries()) {
                JSONArray e = new JSONArray();
                e.add(w.getId()); e.add(w.getMinAmt()); e.add(w.getMaxAmt()); e.add(W.bits(w.getWeight())); e.add(w.getGuaranteed());
                entries.add(e);
            }
            row.put("entries", entries);
            all.add(row);
        }
        JSONObject out = new JSONObject();
        out.put("jars", all);
        out.put("ids", ints(new ImplingJarListener().getJARS()));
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
            // Puro-Puro (PuroPuroPlugin, its option handler, CropCircleController, ImpDefenderBehavior).
            case "puroDefine": {
                puro = new content.minigame.puropuro.PuroPuroPlugin();
                try { puro.newInstance(null); } catch (RuntimeException e) { throw e; } catch (Throwable e) { throw new IllegalStateException(e); }
                return new JSONArray() {{ addAll(W.registered); }};
            }
            // ImpBoxListener (with ImpBoxDialogueFile and ImpBoxRefusal).
            case "impDefine": {
                content.global.skill.hunter.ImpBoxListener l = new content.global.skill.hunter.ImpBoxListener();
                l.defineListeners();
                l.defineInterfaceListeners();
                return new JSONArray() {{ addAll(W.registered); }};
            }
            case "impUse": {
                kotlin.jvm.functions.Function3<core.game.node.entity.player.Player, Node, Node, Boolean> h = W.useAny.get("ITEM|" + num(op, "with"));
                if (h == null) return "none";
                return h.invoke(W.player, new Item(num(op, "item"), num(op, "amount")), new Item(num(op, "with")));
            }
            case "impOption": {
                kotlin.jvm.functions.Function2<core.game.node.entity.player.Player, Node, Boolean> h = W.handlers.get("ITEM|" + num(op, "item") + "|" + op.get("option"));
                if (h == null) return "none";
                return h.invoke(W.player, new Item(num(op, "item")));
            }
            case "impOpen": {
                kotlin.jvm.functions.Function2<core.game.node.entity.player.Player, core.game.component.Component, Boolean> h = W.ifaceOpen.get(478);
                if (h == null) return "none";
                return h.invoke(W.player, new core.game.component.Component(478));
            }
            case "impIface": {
                kotlin.jvm.functions.Function6<core.game.node.entity.player.Player, core.game.component.Component, Integer, Integer, Integer, Integer, Boolean> h = W.ifaceOn.get(478);
                if (h == null) return "none";
                return h.invoke(W.player, new core.game.component.Component(478), num(op, "opcode"), num(op, "button"), num(op, "slot"), -1);
            }
            case "impConversation": new content.global.skill.hunter.ImpBoxDialogueFile(num(op, "box")).addConversation(); return null;
            case "impExec": W.execs.get(num(op, "n")).invoke(W.player, new NPC(1531)); return null;
            case "impRefusal": {
                content.global.skill.hunter.ImpBoxRefusal r = content.global.skill.hunter.ImpBoxRefusal.Companion.getRefusal(W.player, new Item(num(op, "item")));
                return r == null ? null : r.name();
            }
            case "impText": content.global.skill.hunter.ImpBoxListener.Companion.setText(W.player, num(op, "box"), Boolean.TRUE.equals(op.get("self"))); return null;
            case "puroNew": puro = new content.minigame.puropuro.PuroPuroPlugin(); return null;
            case "puroConfigure": puro.configure(); return null;
            case "puroWheat": return wheat();
            case "puroEnter": return puro.enter(entity(op));
            case "puroLeave": return puro.leave(entity(op), Boolean.TRUE.equals(op.get("logout")));
            case "puroInteract": {
                Node target = op.containsKey("target") ? W.npcs.get(num(op, "target")) : puroNode(op);
                return puro.interact(op.containsKey("by") ? W.npcs.get(num(op, "by")) : W.player, target, null);
            }
            case "puroWorld": {
                JSONArray done = new JSONArray();
                for (Pulse p : new java.util.ArrayList<>(W.world)) {
                    boolean d = p.update();
                    if (d) W.world.remove(p);
                    done.add(d);
                }
                return done;
            }
            case "puroOption": {
                core.game.interaction.OptionHandler handler = null;
                for (Object o : W.defined) if (o instanceof core.game.interaction.OptionHandler) handler = (core.game.interaction.OptionHandler) o;
                Node node = puroNode(op);
                JSONObject out = new JSONObject();
                out.put("walk", handler.isWalk(W.player, node));
                out.put("walkPlain", handler.isWalk());
                out.put("result", handler.handle(W.player, node, (String) op.get("option")));
                if (node instanceof Item) out.put("charge", ((Item) node).getCharge());
                return out;
            }
            case "puroUpdate": return W.pulse.update();
            case "cropTick": new content.minigame.puropuro.CropCircleController().tick(); return crop(null);
            case "cropDefine": new content.minigame.puropuro.CropCircleController().defineListeners(); return new JSONArray() {{ addAll(W.registered); }};
            case "cropInteract": {
                Scenery sc = scenery(op);
                return crop(W.handlers.get("SCENERY|" + sc.getId() + "|" + op.get("option")).invoke(W.player, sc));
            }
            case "cropLogin": new content.minigame.puropuro.CropCircleController().login(W.player); return null;
            case "defHook": {
                NPC n = W.npcs.get(num(op, "npc"));
                switch ((String) op.get("hook")) {
                    case "create": n.behavior.onCreation(n); return null;
                    default: return n.behavior.tick(n);
                }
            }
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
            case "implTables": return implTables();
            case "implRegister": {
                // ClassScanner in scan order: ImplingBehavior (NPCBehavior.register), ImplingController
                // (Commands.defineCommands; the TickListener is the oracle's implTick), ImplingSpawnerBehavior.
                ImplingBehavior impling = new ImplingBehavior();
                NPCBehavior.register(impling.getIds(), impling);
                new ImplingController().defineCommands();
                ImplingSpawnerBehavior spawner = new ImplingSpawnerBehavior();
                NPCBehavior.register(spawner.getIds(), spawner);
                return implState(null);
            }
            case "implCycle": ImplingController.Companion.setNextCycle(num(op, "n")); return implState(null);
            case "implTicks": W.state.put("ticks", op.get("n")); return null;
            case "implTick": new ImplingController().tick(); return implState(null);
            case "implClear": ImplingController.Companion.clearSomeImplings(num(op, "n")); return implState(null);
            case "implGenerateAt":
                ImplingController.Companion.generateSpawnersAt(W.location(op.get("at")), ImplingSpawnTypes.valueOf((String) op.get("type")));
                return implState(null);
            case "implDeregister":
                return implState(ImplingController.Companion.deregister(W.npcs.get(num(op, "npc")), Boolean.TRUE.equals(op.get("graceful"))));
            case "implHook": {
                NPC npc = W.npcs.get(num(op, "npc"));
                String hook = (String) op.get("hook");
                Object r = null;
                switch (hook) {
                    case "tick": r = npc.behavior.tick(npc); break;
                    case "create": npc.behavior.onCreation(npc); break;
                    case "init": npc.init(); break;
                    case "respawn": npc.behavior.onRespawn(npc); break;
                    case "death": npc.behavior.onDeathFinished(npc, W.player); break;
                    case "drops": {
                        java.util.ArrayList<Item> drops = new java.util.ArrayList<>();
                        drops.add(new Item(526, 1)); drops.add(new Item(995, 10));
                        npc.behavior.onDropTableRolled(npc, W.player, drops);
                        r = drops.size();
                        break;
                    }
                    case "attack": {
                        core.game.node.entity.Entity attacker = op.get("by") == null ? W.player : W.npcs.get(num(op, "by"));
                        r = npc.behavior.canBeAttackedBy(npc, attacker, core.game.node.entity.combat.CombatStyle.valueOf((String) op.get("style")), Boolean.TRUE.equals(op.get("message")));
                        break;
                    }
                    case "clip": {
                        core.game.world.map.path.ClipMaskSupplier c = npc.behavior.getClippingSupplier(npc);
                        r = c == null ? null : c.getClippingFlag(0, 2348, 3610);
                        break;
                    }
                    default: throw new IllegalStateException(hook);
                }
                JSONObject st = implState(r);
                st.put("behavior", W.behaviorName(npc.behavior));
                st.put("id", npc.getId());
                return st;
            }
            case "falconTable": return falconTable();
            case "falconryRegister": {
                // ClassScanner's ACTIVITY branch: ActivityManager.register(new FalconryActivityPlugin()).
                ActivityManager.register(new FalconryActivityPlugin());
                return new JSONArray() {{ addAll(W.registered); }};
            }
            case "falconryStart":
                return ActivityManager.start(W.player, "falconry", Boolean.TRUE.equals(op.get("login")));
            case "falconryLeave":
                // The registered plugin's leave, as StileShortcut and PiscFalconryListener call it (an instance zone's is the same body).
                return ActivityManager.getActivity("falconry").leave(entity(op), Boolean.TRUE.equals(op.get("logout")));
            case "falconryEnter":
                return ActivityManager.getActivity("falconry").enter(entity(op));
            case "falconryTeleport":
                return ActivityManager.getActivity("falconry").teleport(W.player, num(op, "type"), null);
            case "falconryInteract":
                return ActivityManager.getActivity("falconry").interact(W.player, null, null);
            case "falconrySpawn":
                return W.loc(ActivityManager.getActivity("falconry").getSpawnLocation());
            case "falconryOption": {
                Node node = op.get("npc") == null ? null : W.npcs.get(num(op, "npc"));
                return new FalconryActivityPlugin.FalconryPlugin().handle(W.player, node, (String) op.get("option"));
            }
            case "falconryWalk": {
                FalconryActivityPlugin.FalconryPlugin plugin = new FalconryActivityPlugin.FalconryPlugin();
                JSONArray a = new JSONArray();
                a.add(plugin.isWalk());
                a.add(plugin.isWalk(W.player, W.npcs.get(num(op, "npc"))));
                return a;
            }
            case "falconryEquipment": {
                // The equipment plugin FalconryPlugin.newInstance defined (its anonymous class), fired as EquipHandler does.
                for (Object p : W.defined) {
                    if (p.getClass().getName().endsWith("FalconryPlugin$1")) {
                        Object r = ((core.plugin.Plugin<?>) p).fireEvent((String) op.get("event"), W.player, new Item(num(op, "item")));
                        return W.json(r);
                    }
                }
                return "none";
            }
            case "rename":
                W.state.put("name", op.get("to"));
                return null;
            case "npcMove": {
                // A plain NPC steps: its location is a new Location object.
                W.npcs.get(num(op, "npc")).setLocation(W.location(op.get("to")));
                return null;
            }
            case "piscBorders": {
                JSONArray a = new JSONArray();
                for (core.game.world.map.zone.ZoneBorders b : new PiscFalconryListener().defineAreaBorders()) a.add(b.json());
                return a;
            }
            case "piscLeave":
                new PiscFalconryListener().areaLeave(entity(op), Boolean.TRUE.equals(op.get("logout")));
                return null;
            case "bnetTable": return bnetTable();
            case "jarTables": return jarTables();
            case "bnetInstall": {
                // HunterPlugin.newInstance's ClassScanner.definePlugin(new HunterNetPlugin()) and (new HunterItemPlugin()).
                try {
                    new HunterPlugin.HunterNetPlugin().newInstance(null);
                    new HunterPlugin.HunterItemPlugin().newInstance(null);
                } catch (Throwable e) {
                    throw new IllegalStateException(e);
                }
                return new JSONArray() {{ addAll(W.registered); }};
            }
            case "jarDefine": {
                // ClassScanner's InteractionListener branch: the constructor, then defineListeners().
                new content.global.handlers.item.ImplingJarListener().defineListeners();
                return new JSONArray() {{ addAll(W.registered); }};
            }
            case "catch":
                return new HunterPlugin.HunterNetPlugin().handle(W.player, W.npcs.get(num(op, "npc")), "catch");
            case "itemOption":
                return new HunterPlugin.HunterItemPlugin().handle(W.player, new Item(num(op, "item"), num(op, "amount")), (String) op.get("option"));
            case "jarLoot":
                return W.listener.invoke(W.player, new Item(num(op, "item"), num(op, "amount")));
            case "useIds": return ints(HunterPlugin.HuntingItemUseWithHandler.getIds());
            case "useWith": {
                // The used item first, the trap second (an item used on a scenery).
                NodeUsageEvent event = new NodeUsageEvent(W.player, 0, new Item(num(op, "item")), scenery(op));
                return new HunterPlugin.HuntingItemUseWithHandler().handle(event);
            }
            // Pitfalls (HunterPitfall.kt, in the default package: reached by reflection).
            case "pitDefine": {
                core.game.interaction.InteractionListener l = (core.game.interaction.InteractionListener) instance("PitfallListeners");
                l.defineListeners();
                JSONArray a = new JSONArray();
                a.addAll(W.registered);
                return a;
            }
            case "pitDest": {
                Scenery s = scenery(op);
                kotlin.jvm.functions.Function2<core.game.node.entity.Entity, Node, Location> d =
                    W.destinations.get("SCENERY|" + s.getId() + "|" + op.get("option"));
                return W.loc(d.invoke(W.player, s));
            }
            case "pitOn": {
                Scenery s = scenery(op);
                return W.handlers.get("SCENERY|" + s.getId() + "|" + op.get("option")).invoke(W.player, s);
            }
            case "tease": {
                NPC n = W.npcs.get(num(op, "npc"));
                return W.handlers.get("NPC|" + n.getId() + "|tease").invoke(W.player, n);
            }
            case "pulses": {
                JSONArray done = new JSONArray();
                for (int i = 0; i < num(op, "n"); i++) {
                    for (Pulse p : new java.util.ArrayList<>(W.world)) {
                        boolean d = p.update();
                        if (d) { W.world.remove(p); done.add(i); }
                    }
                }
                return done;
            }
            case "place": {
                W.npcs.get(num(op, "npc")).setLocation(W.location(op.get("to")));
                return null;
            }
            case "attr": {
                Object v = op.get("value");
                W.player.getAttributes().put((String) op.get("key"), "long".equals(op.get("kind")) ? (Object) ((Number) v).longValue() : (Object) ((Number) v).intValue());
                return null;
            }
            case "npcAttr": {
                W.npcs.get(num(op, "npc")).getAttributes().put((String) op.get("key"), W.location(op.get("value")));
                return null;
            }
            case "pitNpc": {
                core.game.node.entity.npc.AbstractNPC proto = (core.game.node.entity.npc.AbstractNPC) instance("PitfallNPC");
                core.game.node.entity.npc.AbstractNPC n = proto.construct(num(op, "id"), W.location(op.get("at")));
                JSONObject r = new JSONObject();
                r.put("ids", ints(n.getIds()));
                r.put("attackable", n.isAttackable(W.player, core.game.node.entity.combat.CombatStyle.MELEE, true));
                r.put("ignorePlayer", n.isIgnoreAttackRestrictions(W.player));
                r.put("ignoreNpc", n.isIgnoreAttackRestrictions(n));
                r.put("walkRadius", n.walkRadius());
                return r;
            }
            // Kebbit tracking (HunterTracking and its subclasses).
            case "trackDefine": {
                String k = (String) op.get("kind");
                content.global.skill.hunter.tracking.HunterTracking t = "polar".equals(k)
                    ? new content.global.skill.hunter.tracking.PolarKebbitHunting()
                    : new content.global.skill.hunter.tracking.CommonKebbitEast();
                try { t.newInstance(null); } catch (RuntimeException e) { throw e; } catch (Throwable e) { throw new IllegalStateException(e); }
                W.trackers.put(k, t);
                JSONArray a = new JSONArray();
                a.addAll(W.registered);
                return a;
            }
            case "track": {
                content.global.skill.hunter.tracking.HunterTracking t =
                    (content.global.skill.hunter.tracking.HunterTracking) W.trackers.get((String) op.get("kind"));
                return t.handle(W.player, scenery(op), (String) op.get("option"));
            }
            case "trail": {
                content.global.skill.hunter.tracking.HunterTracking t =
                    (content.global.skill.hunter.tracking.HunterTracking) W.trackers.get((String) op.get("kind"));
                Object list = W.player.getAttributes().peek(t.getAttribute());
                JSONObject r = new JSONObject();
                JSONArray a = new JSONArray();
                if (list != null) for (Object d : (java.util.List<?>) list) a.add(d.toString());
                r.put("trail", list == null ? null : a);
                r.put("index", W.player.getAttributes().peek(t.getIndexAttribute()));
                JSONArray links = new JSONArray();
                for (Object d : t.getLinkingTrails()) links.add(d.toString());
                r.put("linking", links);
                return r;
            }
            default:
                throw new IllegalStateException(kind);
        }
    }

    /** A new instance of a default-package class (HunterPitfall.kt's). */
    private static Object instance(String name) {
        try {
            java.lang.reflect.Constructor<?> c = Class.forName(name).getDeclaredConstructor();
            c.setAccessible(true);
            return c.newInstance();
        } catch (java.lang.reflect.InvocationTargetException e) {
            if (e.getCause() instanceof RuntimeException) throw (RuntimeException) e.getCause();
            throw new IllegalStateException(e);
        } catch (ReflectiveOperationException e) {
            throw new IllegalStateException(e);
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
