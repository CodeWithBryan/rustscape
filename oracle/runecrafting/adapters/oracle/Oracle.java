package oracle;

import content.global.skill.runecrafting.Altar;
import content.global.skill.runecrafting.CombinationRunePlugin;
import content.global.skill.runecrafting.MysteriousRuinListener;
import content.global.skill.runecrafting.TalismanEnchantingListener;
import content.global.skill.runecrafting.PouchManager;
import content.global.skill.runecrafting.RunePouchPlugin;
import content.global.skill.runecrafting.MysteriousRuins;
import content.global.skill.runecrafting.RuneCraftPulse;
import content.global.skill.runecrafting.Rune;
import content.global.skill.runecrafting.RunecraftingPlugin;
import content.global.skill.runecrafting.Staff;
import content.global.skill.runecrafting.Talisman;
import content.global.skill.runecrafting.Tiara;
import content.global.travel.EssenceTeleport;
import content.global.skill.runecrafting.abyss.AbyssLoc;
import content.global.skill.runecrafting.abyss.AbyssPlugin;
import content.global.skill.runecrafting.abyss.AbyssalNPC;
import core.game.node.Node;
import core.game.node.entity.npc.NPC;
import core.game.node.entity.player.Player;
import core.game.node.item.Item;
import core.game.node.scenery.Scenery;
import core.game.world.map.Location;
import java.io.BufferedReader;
import java.io.InputStreamReader;
import java.io.PrintStream;
import java.nio.charset.StandardCharsets;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;
import org.json.simple.parser.JSONParser;

/** Drives the unmodified runecrafting sources over the recording world, one JSON case per line. */
public final class Oracle {
    private static final Player PLAYER = new Player();
    private static RunecraftingPlugin plugin;
    private static final CombinationRunePlugin COMBINATION = new CombinationRunePlugin();
    private static final RunePouchPlugin POUCHES = new RunePouchPlugin();

    public static void main(String[] args) throws Throwable {
        JSONParser parser = new JSONParser();
        W.trace = new JSONArray();
        W.state = new JSONObject();
        plugin = (RunecraftingPlugin) new RunecraftingPlugin().newInstance(null);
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
        W.state = (JSONObject) copy(c.get("state"));
        W.pulses.clear();
        W.scripts.clear();
        W.handlers.clear();
        W.actions.clear();
        PLAYER.pouchManager = new PouchManager(PLAYER);
        Object saved = W.state.get("pouches");
        if (saved != null) PLAYER.pouchManager.parse((JSONArray) saved);
        JSONArray results = new JSONArray();
        for (Object o : (JSONArray) c.get("ops")) {
            JSONObject op = (JSONObject) o;
            W.trace = new JSONArray();
            Object revision = W.state.get("revision");
            core.ServerConstants.RUNECRAFTING_FORMULA_REVISION = revision == null ? 530 : i(revision);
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

    private static int i(Object o) { return ((Number) o).intValue(); }

    /** ["scenery", id, x, y, z], ["npc", id] or ["item", id]. */
    private static Node node(Object o) {
        JSONArray n = (JSONArray) o;
        int id = i(n.get(1));
        switch ((String) n.get(0)) {
            case "scenery": return new Scenery(id, new Location(i(n.get(2)), i(n.get(3)), i(n.get(4))));
            case "npc": return new NPC(id);
            case "item": return new Item(id);
            default: throw new IllegalArgumentException((String) n.get(0));
        }
    }

    private static Object name(Enum<?> e) { return e == null ? null : e.name(); }

    @SuppressWarnings("unchecked")
    private static Object step(JSONObject op) {
        String kind = (String) op.get("op");
        switch (kind) {
            case "registrations":
                try {
                    new RunecraftingPlugin().newInstance(null);
                } catch (Throwable t) {
                    throw new IllegalStateException(t);
                }
                return null;
            case "lookups": {
                JSONObject all = new JSONObject();
                JSONArray altars = new JSONArray(), ruins = new JSONArray(), talismans = new JSONArray(), tiaras = new JSONArray(),
                        staffs = new JSONArray(), runes = new JSONArray(), wizards = new JSONArray();
                for (Object id : (JSONArray) op.get("objects")) {
                    Scenery s = new Scenery(i(id), new Location(0, 0, 0));
                    altars.add(name(Altar.forObject(s)));
                    ruins.add(name(MysteriousRuins.forObject(s)));
                }
                for (Object id : (JSONArray) op.get("items")) {
                    Item item = new Item(i(id));
                    talismans.add(name(Talisman.forItem(item)));
                    tiaras.add(name(Tiara.forItem(item)));
                    staffs.add(name(Staff.forItem(item)));
                    runes.add(name(Rune.forItem(item)));
                }
                for (Object id : (JSONArray) op.get("npcs")) wizards.add(EssenceTeleport.Wizard.Companion.forNPC(i(id)).name());
                all.put("altars", altars); all.put("ruins", ruins); all.put("talismans", talismans); all.put("tiaras", tiaras);
                all.put("staffs", staffs); all.put("runes", runes); all.put("wizards", wizards);
                return all;
            }
            case "tables": {
                JSONObject all = new JSONObject();
                JSONArray rows = new JSONArray();
                for (Rune r : Rune.values()) {
                    JSONArray row = new JSONArray();
                    row.add(r.name()); row.add(r.getRune().getId()); row.add(r.getLevel()); row.add(W.bits(r.getExperience()));
                    JSONArray m = new JSONArray();
                    for (int v : r.getMultiple()) m.add(v);
                    row.add(m); row.add(r.isNormal());
                    rows.add(row);
                }
                all.put("runes", rows);
                rows = new JSONArray();
                for (Altar a : Altar.values()) {
                    JSONArray row = new JSONArray();
                    row.add(a.name()); row.add(a.getObjectId()); row.add(a.getPortal()); row.add(a.getRiftId()); row.add(name(a.getRune()));
                    row.add(name(a.getRuin())); row.add(name(a.getTalisman())); row.add(name(a.getTiara())); row.add(name(a.getStaff())); row.add(a.isOurania());
                    rows.add(row);
                }
                all.put("altars", rows);
                rows = new JSONArray();
                for (MysteriousRuins r : MysteriousRuins.values()) {
                    JSONArray row = new JSONArray(), ids = new JSONArray();
                    for (int v : r.getObjectIds()) ids.add(v);
                    row.add(r.name()); row.add(ids); row.add(r.getBase().json()); row.add(r.getEnd().json());
                    row.add(name(r.getTalisman())); row.add(name(r.getTiara())); row.add(name(r.getStaff()));
                    rows.add(row);
                }
                all.put("ruins", rows);
                rows = new JSONArray();
                for (Talisman t : Talisman.values()) {
                    JSONArray row = new JSONArray();
                    row.add(t.name()); row.add(t.getItem().getId()); row.add(name(t.getRuin())); row.add(name(t.getTiara())); row.add(name(t.getStaff()));
                    rows.add(row);
                }
                all.put("talismans", rows);
                rows = new JSONArray();
                for (Tiara t : Tiara.values()) {
                    JSONArray row = new JSONArray();
                    row.add(t.name()); row.add(t.getItem().getId()); row.add(W.bits(t.getExperience())); row.add(name(t.getTalisman()));
                    rows.add(row);
                }
                all.put("tiaras", rows);
                rows = new JSONArray();
                for (Staff t : Staff.values()) {
                    JSONArray row = new JSONArray();
                    row.add(t.name()); row.add(t.getItem().getId()); row.add(name(t.getTalisman()));
                    rows.add(row);
                }
                all.put("staffs", rows);
                rows = new JSONArray();
                for (EssenceTeleport.Wizard w : EssenceTeleport.Wizard.values()) {
                    JSONArray row = new JSONArray();
                    row.add(w.name()); row.add(w.getNpc()); row.add(w.getMask()); row.add(w.getLocation().json());
                    rows.add(row);
                }
                all.put("wizards", rows);
                rows = new JSONArray();
                for (Location l : EssenceTeleport.INSTANCE.getLOCATIONS()) rows.add(l.json());
                all.put("locations", rows);
                return all;
            }
            case "set":
                W.state.putAll((JSONObject) copy(op.get("state")));
                return null;
            case "handle":
                return plugin.handle(PLAYER, node(op.get("node")), (String) op.get("option"));
            case "teleport":
                EssenceTeleport.teleport(new NPC(i(op.get("npc"))), PLAYER);
                return null;
            case "home":
                EssenceTeleport.home(PLAYER, node(op.get("node")));
                return null;
            case "pulse":
                return W.pulses.get(i(op.get("pulse"))).pulse();
            case "update":
                return W.pulses.get(i(op.get("pulse"))).update();
            case "running":
                return W.pulses.get(i(op.get("pulse"))).isRunning();
            case "ruinListeners":
                new MysteriousRuinListener().defineListeners();
                return null;
            case "enchantListeners":
                new TalismanEnchantingListener().defineListeners();
                return null;
            case "action":
                W.actions.get(i(op.get("action"))).handle(PLAYER, i(op.get("button")));
                return null;
            case "useWith": {
                Object h = W.handlers.get("use:SCENERY:" + i(op.get("used")) + ":" + i(op.get("with")));
                if (h == null) return "none";
                return ((kotlin.jvm.functions.Function3<Object, Object, Object, Object>) h)
                        .invoke(PLAYER, new Item(i(op.get("used"))), new Scenery(i(op.get("with")), new Location(2984, 3291, 0)));
            }
            case "on": {
                Object h = W.handlers.get("on:SCENERY:" + i(op.get("id")) + ":" + op.get("option"));
                if (h == null) return "none";
                return ((kotlin.jvm.functions.Function2<Object, Object, Object>) h)
                        .invoke(PLAYER, new Scenery(i(op.get("id")), new Location(2984, 3291, 0)));
            }
            case "equip": {
                Object h = W.handlers.get((Boolean.TRUE.equals(op.get("equip")) ? "equip:" : "unequip:") + i(op.get("id")));
                if (h == null) return "none";
                return ((kotlin.jvm.functions.Function2<Object, Object, Object>) h).invoke(PLAYER, new Item(i(op.get("id"))));
            }
            case "script":
                return W.scripts.get(i(op.get("script"))).invoke(i(op.get("stage")));
            case "combine":
                return COMBINATION.handle(new core.game.interaction.NodeUsageEvent(PLAYER, new Item(i(op.get("used"))),
                        new Scenery(i(op.get("with")), new Location(2841, 4830, 0))));
            case "pouch":
                return POUCHES.handle(PLAYER, new Item(i(op.get("id"))), (String) op.get("option"));
            case "pouches": {
                JSONObject root = new JSONObject();
                PLAYER.pouchManager.save(root);
                return root.get("pouches");
            }
            case "repair":
                return PLAYER.pouchManager.repair(op.get("target") == null ? null : i(op.get("target")));
            case "abyssListeners":
                new AbyssPlugin().defineListeners();
                return null;
            case "abyssOn": {
                String type = (String) op.get("type");
                int id = i(op.get("id"));
                String option = (String) op.get("option");
                Object h = W.handlers.get("on:" + type + ":" + id + ":" + option);
                if (h == null) h = W.handlers.get("onType:" + type + ":" + option);
                if (h == null) return "none";
                Node target = "NPC".equals(type) ? new NPC(id) : new Scenery(id, location(op.get("at")));
                seed();
                try {
                    return ((kotlin.jvm.functions.Function2<Object, Object, Object>) h).invoke(PLAYER, target);
                } finally {
                    unseed();
                }
            }
            case "abyssLoc": {
                AbyssLoc l = new AbyssLoc(((Number) op.get("radius")).doubleValue(), ((Number) op.get("angle")).doubleValue());
                JSONObject all = new JSONObject();
                all.put("segment", l.getSegment());
                all.put("abs", l.toAbs().json());
                all.put("attract", W.bits(l.attract(1).getRadius()));
                all.put("valid", l.isValid());
                return all;
            }
            case "abyssFromAbs": {
                AbyssLoc l = AbyssLoc.Companion.fromAbs(location(op.get("at")));
                JSONArray a = new JSONArray();
                a.add(W.bits(l.getRadius()));
                a.add(W.bits(l.getAngle()));
                return a;
            }
            case "innerRing":
                return AbyssPlugin.Companion.innerRing(new Scenery(1, location(op.get("at")))).json();
            case "abyssalDeath": {
                AbyssalNPC npc = new AbyssalNPC(i(op.get("npc")), new Location(3021, 4812, 0));
                npc.finalizeDeath("npc".equals(op.get("killer")) ? new NPC(2263) : PLAYER);
                return null;
            }
            case "multiplier":
                return RuneCraftPulse.getMultiplier(i(op.get("level")), Rune.valueOf((String) op.get("rune")), i(op.get("revision")),
                        Boolean.TRUE.equals(op.get("diary")));
            default:
                throw new IllegalArgumentException(kind);
        }
    }

    private static Location location(Object o) {
        JSONArray a = (JSONArray) o;
        return new Location(i(a.get(0)), i(a.get(1)), i(a.get(2)));
    }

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

    /** The case's "tlrSeed" becomes the thread's seed before an option runs. */
    private static void seed() {
        Object seed = W.state.get("tlrSeed");
        if (seed == null) return;
        java.util.concurrent.ThreadLocalRandom.current();
        U.putLong(Thread.currentThread(), SEED, ((Number) seed).longValue());
    }

    /** The seed the option left is the case's, for the next option. */
    @SuppressWarnings("unchecked")
    private static void unseed() {
        if (W.state.get("tlrSeed") == null) return;
        W.state.put("tlrSeed", U.getLong(Thread.currentThread(), SEED));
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
