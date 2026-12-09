package oracle;

import java.io.*;
import java.lang.reflect.*;
import java.nio.ByteBuffer;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Paths;
import java.security.MessageDigest;
import java.util.*;
import kotlin.jvm.functions.Function1;
import org.json.simple.*;
import org.json.simple.parser.JSONParser;
import core.cache.def.impl.SceneryDefinition;
import core.game.node.Node;
import core.game.node.entity.Entity;
import core.game.node.entity.player.Player;
import core.game.node.scenery.Constructed;
import core.game.node.scenery.Scenery;
import core.game.system.task.Pulse;
import core.game.world.map.*;
import core.game.world.map.build.DynamicRegion;
import core.game.world.map.zone.*;
import core.game.system.config.XteaParser;
import content.global.skill.construction.*;

/**
 * Runs one case (oracle.boot.Boot gives every case a class loader of its own, so RegionManager's cache, the
 * flag arrays and DynamicRegion's reserved areas start fresh) against the unchanged HouseManager, Room,
 * HouseZone, the region specification DSL, DynamicRegion, Region, RegionChunk and RegionManager over the real
 * cache regions, and returns what they did after every operation.
 */
public class Support {
    public static class Failure extends RuntimeException {}

    static Map input;
    static List<Object> events;
    static List<String> frames;
    static Map<String, Integer> answerCalls;
    static Map cache;
    public static List<Pulse> queue;
    static Map<String, Player> players;
    /** Repository.getPlayerByName's map (the case's players by name). */
    public static Player playerNamed(String name) { return players.get(name); }
    /** The handler of the last sendInputDialogue, for the "input" op. */
    public static kotlin.jvm.functions.Function1<Object, kotlin.Unit> inputHandler;
    /** Repository.players: the case's players in name order, read through on every access. */
    public static final List<Player> PLAYER_LIST = new AbstractList<Player>() {
        public Player get(int i) { return new ArrayList<>(players.values()).get(i); }
        public int size() { return players.size(); }
    };
    static IdentityHashMap<Object, String> labels;
    public static core.net.IoSession session;
    static int copies;

    public static int n(Object v) { return ((Number) v).intValue(); }
    public static boolean b(Map m, String k) { return Boolean.TRUE.equals(m.get(k)); }
    public static Location location(Object v) {
        if (v == null) return null;
        List l = (List) v;
        if ("DBASE".equals(l.get(0))) return players.get("owner").getHouseManager().getDungeonRegion().getBaseLocation().transform(n(l.get(1)), n(l.get(2)), l.size() > 3 ? n(l.get(3)) : 0);
        if ("BASE".equals(l.get(0))) return players.get("owner").getHouseManager().getHouseRegion().getBaseLocation().transform(n(l.get(1)), n(l.get(2)), l.size() > 3 ? n(l.get(3)) : 0);
        return new Location(n(l.get(0)), n(l.get(1)), n(l.get(2)));
    }
    public static Object coords(Location l) { return l == null ? null : Arrays.asList(l.getX(), l.getY(), l.getZ()); }
    static byte[] bytes(String s) { byte[] b = new byte[s.length() / 2]; for (int i = 0; i < b.length; i++) b[i] = (byte) Integer.parseInt(s.substring(i * 2, i * 2 + 2), 16); return b; }
    static String hex(byte[] v) { StringBuilder s = new StringBuilder(); for (byte x : v) s.append(String.format("%02x", x & 255)); return s.toString(); }
    static Map<String, Object> map(Object... v) { Map<String, Object> m = new TreeMap<>(); for (int i = 0; i < v.length; i += 2) m.put((String) v[i], v[i + 1]); return m; }

    public static void emit(String name, Object... args) {
        List<Object> e = new ArrayList<>();
        e.add(name);
        for (Object a : args) e.add(a instanceof Integer || a instanceof String || a instanceof Boolean || a == null || a instanceof List ? a : String.valueOf(a));
        events.add(e);
    }
    public static void fail(String what) {}
    public static void frame(byte[] bytes) { frames.add(hex(bytes)); }
    public static void submit(Pulse p) { emit("submit", p.getClass().getName(), p.getDelay()); queue.add(p); }
    /** ClockPlugin's Calendar.getInstance().getTime(): the minute the case's "minute" op set, of the current hour. */
    static int minute;
    public static java.util.Date clock() {
        java.util.Calendar c = java.util.Calendar.getInstance();
        c.set(java.util.Calendar.MINUTE, minute);
        return c.getTime();
    }
    public static String copyName() { return "copy" + (++copies); }
    public static String npcName() { return "npc" + (++copies); }
    public static <T> T answer(String name, T fallback) {
        Map answers = (Map) input.get("answers");
        if (answers == null || !answers.containsKey(name)) return fallback;
        Object v = answers.get(name);
        if (v instanceof Long) v = ((Long) v).intValue();
        return (T) v;
    }
    // ------------------------------------------------------------------ furnishing
    static List<core.plugin.Plugin<?>> plugins;
    static Map<Integer, Object> interfaces;
    static core.game.dialogue.DialoguePlugin dialogue;
    static int randoms;
    static BuildOptionPlugin buildOption;
    public static int random(int max) {
        List r = (List) input.get("random");
        int v = r == null || randoms >= r.size() ? 1 : n(r.get(randoms));
        randoms++;
        emit("random", max, v);
        return v;
    }
    public static void definePlugin(core.plugin.Plugin<?> p) { plugins.add(p); }
    // ------------------------------------------------------------------ servants
    public static core.game.interaction.UseWithHandler useHandler;
    /** The OBJECT_TYPE UseWithHandlers in registration order, and the InteractionListener handlers. */
    public static List<core.game.interaction.UseWithHandler> objectHandlers;
    public static Map<String, Object> listeners;
    static Map<String, core.game.node.entity.npc.NPC> npcs;
    /** DialogueInterpreter.open(dialogueKey, args): the plugin registered under the key (getIds), else false. */
    public static boolean openDialogueId(Player p, int key, Object[] args) {
        List<Object> values = new ArrayList<>();
        for (Object a : args) values.add(value(a));
        emit("openDialogueId", p.getName(), key, values);
        for (core.plugin.Plugin<?> plugin : plugins) {
            if (!(plugin instanceof core.game.dialogue.DialoguePlugin)) continue;
            core.game.dialogue.DialoguePlugin d = (core.game.dialogue.DialoguePlugin) plugin;
            for (int id : d.getIds()) if (id == key) {
                dialogue = d.newInstance(p);
                if (!dialogue.open(args)) { dialogue = null; return false; }
                return true;
            }
        }
        return false;
    }
    /** The NPC an op names: "servant" (the house's servant) or a guild NPC the case made ("npc" op). */
    static core.game.node.entity.npc.NPC npcArg(Map a, HouseManager h) {
        Object t = a.getOrDefault("npc", "servant");
        if ("servant".equals(t)) return h.getServant();
        return npcs.get(t);
    }
    static Object servantValue(Servant s) {
        if (s == null) return null;
        core.game.node.item.Item i = s.getItem();
        return map("type", s.getType().name(), "uses", s.getUses(), "item", i == null ? null : Arrays.asList(i.getId(), i.getAmount()), "greet", s.isGreet(),
            "npc", s.getName(), "location", coords(s.getLocation()), "invisible", s.invisibleFlag,
            "lastFetch", value(s.getAttributes().get("con:lastfetch")), "lastFetchType", value(s.getAttributes().get("con:lastfetchtype")));
    }
    public static void onInterface(int id, Object handler) { interfaces.put(id, handler); }
    // ------------------------------------------------------------------ the workshop's tick model
    static Map<Integer, Object> closeListeners;
    public static void onClose(int id, Object handler) { closeListeners.put(id, handler); }
    /** Queued scripts: {entity, script, stage, wait}; forceMoves: {player, dest, callback}; timers by entity name. */
    static List<Object[]> scripts, moves;
    public static Map<String, Object[]> timers;
    static int delay;
    static core.game.node.entity.Entity timerEntity;
    public static void queueScript(core.game.node.entity.Entity e, int d, kotlin.jvm.functions.Function1 script) {
        if (!b(input, "workshop") && !b(input, "kitchen") && !b(input, "halls")) return;
        scripts.add(new Object[] { e, script, 0, Math.max(0, d - 1) });
    }
    public static void delayScript(int ticks) { delay = ticks; }
    public static void forceMove(Player p, Location dest, kotlin.jvm.functions.Function0 callback) { moves.add(new Object[] { p, dest, callback }); }
    public static void registerTimer(core.game.node.entity.Entity e, core.game.system.timer.RSTimer t) { timers.put(e.getName(), new Object[] { e, t }); }
    public static void removeTimer(core.game.node.entity.Entity e, String identifier) {
        emit("removeTimer", e.getName(), identifier);
        Object[] t = timers.get(e.getName());
        if (t != null && ((core.game.system.timer.RSTimer) t[1]).getIdentifier().equals(identifier)) { timers.remove(e.getName()); ((core.game.system.timer.RSTimer) t[1]).onRemoval(e); }
    }
    public static void removeTimerOf(core.game.node.entity.Entity e, Class<?> c) {
        emit("removeTimerOf", e.getName(), c.getSimpleName());
        Object[] t = timers.get(e.getName());
        if (t != null && c.isInstance(t[1])) { timers.remove(e.getName()); ((core.game.system.timer.RSTimer) t[1]).onRemoval(e); }
    }
    public static List<core.game.node.entity.npc.NPC> localNpcs(Location l, int distance) {
        emit("findLocalNPCs", coords(l), distance);
        List<core.game.node.entity.npc.NPC> out = new ArrayList<>();
        if (answer("hostile", false)) {
            core.game.node.entity.npc.NPC n = new core.game.node.entity.npc.NPC("hostile", 0, l, null);
            n.getProperties().victim = timerEntity;
            out.add(n);
        }
        return out;
    }
    static void workshopTick() throws Exception {
        int count = scripts.size();
        for (int i = 0; i < count; i++) {
            Object[] q = scripts.remove(0);
            if ((Integer) q[3] > 0) { q[3] = (Integer) q[3] - 1; scripts.add(q); continue; }
            delay = 0;
            boolean done = (Boolean) ((kotlin.jvm.functions.Function1) q[1]).invoke(q[2]);
            if (!done) { q[2] = (Integer) q[2] + 1; q[3] = Math.max(0, delay - 1); scripts.add(q); }
        }
        while (!moves.isEmpty()) {
            Object[] m = moves.remove(0);
            place((Player) m[0], (Location) m[1]);
            if (m[2] != null) ((kotlin.jvm.functions.Function0) m[2]).invoke();
        }
        for (String name : new ArrayList<>(timers.keySet())) {
            Object[] t = timers.get(name);
            if (t == null) continue;
            core.game.node.entity.Entity e = (core.game.node.entity.Entity) t[0];
            core.game.system.timer.RSTimer timer = (core.game.system.timer.RSTimer) t[1];
            timerEntity = e;
            if (!timer.run(e) && timers.get(name) == t) { timers.remove(name); timer.onRemoval(e); }
        }
    }
    static Map<Integer, Object> openListeners;
    public static void onOpen(int id, Object handler) { openListeners.put(id, handler); }
    /** InterfaceManager.open: the component's onOpen listener, if one is registered. */
    public static void opened(Player p, core.game.component.Component c) {
        kotlin.jvm.functions.Function2 f = (kotlin.jvm.functions.Function2) openListeners.get(c.getId());
        if (f != null) emit("onOpen", p.getName(), c.getId(), f.invoke(p, c));
    }
    public static void openDialogue(Player p, String key, Object[] args) {
        List<Object> values = new ArrayList<>();
        for (Object a : args) values.add(value(a));
        emit("openDialogue", p.getName(), key, values);
        int k = core.game.dialogue.DialogueInterpreter.getDialogueKey(key);
        for (core.plugin.Plugin<?> plugin : plugins) {
            if (!(plugin instanceof core.game.dialogue.DialoguePlugin)) continue;
            core.game.dialogue.DialoguePlugin d = (core.game.dialogue.DialoguePlugin) plugin;
            for (int id : d.getIds()) if (id == k) {
                dialogue = d.newInstance(p);
                if (!dialogue.open(args)) dialogue = null;
                return;
            }
        }
        emit("unknownDialogue", key);
    }
    /** DialogueInterpreter.close(): true when `d` was the open dialogue (then closed). */
    public static boolean closeDialogue(core.game.dialogue.DialoguePlugin d) {
        if (!b(input, "rooms") && !b(input, "servants") && !b(input, "portal") && !b(input, "stairs") && !b(input, "benches")) return false;
        if (dialogue != d) return false;
        dialogue = null;
        return true;
    }
    static Object hotspotLabel(Hotspot h) {
        for (Player p : players.values()) {
            Room[][][] all = p.getHouseManager().getRooms();
            for (int z = 0; z < 4; z++) for (int x = 0; x < 8; x++) for (int y = 0; y < 8; y++) {
                Room r = all[z][x][y];
                if (r == null) continue;
                for (int i = 0; i < r.getHotspots().length; i++) if (r.getHotspots()[i] == h) return Arrays.asList(p.getName(), z, x, y, i);
            }
        }
        return null;
    }
    static Object inventoryValue(Player p) {
        List<Object> out = new ArrayList<>();
        core.game.node.item.Item[] slots = p.getInventory().slots;
        for (int i = 0; i < slots.length; i++) if (slots[i] != null) out.add(Arrays.asList(i, slots[i].getId(), slots[i].getAmount()));
        return out;
    }
    static Scenery object(Map a) {
        Location l = location(a.get("location"));
        return RegionManager.getObject(l.getX(), l.getY(), l.getZ(), a.containsKey("id") ? n(a.get("id")) : -1, -1);
    }

    public static Object key(Object node) { return node instanceof Node ? ((Node) node).getName() : null; }
    public static Object value(Object v) {
        if (v == null || v instanceof String || v instanceof Boolean || v instanceof Integer) return v;
        if (v instanceof Long) return map("long", v);
        if (v instanceof Location) return map("location", coords((Location) v));
        if (v instanceof Scenery) { Scenery o = (Scenery) v; return map("scenery", Arrays.asList(o.getId(), o.getLocation().getX(), o.getLocation().getY(), o.getLocation().getZ())); }
        if (v instanceof RoomProperties) return map("room", ((RoomProperties) v).name());
        if (v instanceof BuildHotspot) return map("buildHotspot", ((BuildHotspot) v).name());
        if (v instanceof Hotspot) return map("hotspot", hotspotLabel((Hotspot) v));
        if (v instanceof core.game.node.item.Item) { core.game.node.item.Item i = (core.game.node.item.Item) v; return map("item", Arrays.asList(i.getId(), i.getAmount())); }
        if (v instanceof core.game.node.entity.npc.NPC) return map("npc", ((core.game.node.entity.npc.NPC) v).getName());
        if (v instanceof int[]) { List<Object> l = new ArrayList<>(); for (int i : (int[]) v) l.add(i); return map("ints", l); }
        if (labels.containsKey(v)) return map("object", labels.get(v));
        return map("class", v.getClass().getName());
    }

    // ------------------------------------------------------------------ snapshot
    static Object field(Object o, Class<?> c, String name) throws Exception { Field f = c.getDeclaredField(name); f.setAccessible(true); return f.get(o); }
    static Object bordersValue(ZoneBorders b) { return b == null ? null : Arrays.asList(b.getSouthWestX(), b.getSouthWestY(), b.getNorthEastX(), b.getNorthEastY()); }
    static String sha(String s) throws Exception {
        byte[] d = MessageDigest.getInstance("SHA-256").digest(s.getBytes(StandardCharsets.UTF_8));
        return hex(d).substring(0, 16);
    }
    static String obj(char layer, int x, int y, int i, Scenery o) {
        Location l = o.getLocation();
        return layer + " " + x + " " + y + " " + i + " " + o.getId() + " " + o.getType() + " " + o.getRotation() + " " + l.getX() + "," + l.getY() + "," + l.getZ()
            + (o instanceof Constructed ? " c" : "") + "\n";
    }
    /** Every chunk of the region: rotation, base and current base, both object layers. */
    static String objects(Region r) {
        StringBuilder s = new StringBuilder();
        RegionChunk[][][] chunks = r.getChunks();
        for (int z = 0; z < 4; z++) for (int x = 0; x < 8; x++) for (int y = 0; y < 8; y++) {
            RegionChunk c = chunks[x][y][z];
            Location b = c.getBase(), cb = c.getCurrentBase();
            s.append("chunk ").append(x).append(' ').append(y).append(' ').append(z).append(" rot ").append(c.getRotation())
                .append(" base ").append(b.getX()).append(',').append(b.getY()).append(',').append(b.getZ())
                .append(" current ").append(cb.getX()).append(',').append(cb.getY()).append(',').append(cb.getZ()).append('\n');
            for (int ox = 0; ox < 8; ox++) for (int oy = 0; oy < 8; oy++) for (int i = 0; i < RegionChunk.ARRAY_SIZE; i++) {
                Scenery st = c.getStatObjects()[ox][oy][i];
                if (st != null) s.append(obj('s', ox, oy, i, st));
                Scenery dy = c.getObjects()[ox][oy][i];
                if (dy != null) s.append(obj('d', ox, oy, i, dy));
            }
        }
        return s.toString();
    }
    static String clipping(Region r) {
        StringBuilder s = new StringBuilder();
        Location base = r.getBaseLocation();
        for (int z = 0; z < 4; z++) for (int x = 0; x < 64; x++) {
            for (int y = 0; y < 64; y++) {
                s.append(RegionManager.getClippingFlag(z, base.getX() + x, base.getY() + y)).append(' ')
                    .append(RegionManager.getProjectileFlag(z, base.getX() + x, base.getY() + y)).append(' ');
            }
            s.append('\n');
        }
        return s.toString();
    }
    static void dump(String name, String text) throws IOException {
        String dir = System.getenv("CONSTRUCTION_HOUSE_DUMP");
        if (dir == null) return;
        Files.write(Paths.get(dir, name), text.getBytes(StandardCharsets.UTF_8));
    }
    static int step;

    static Object houseValue(String owner, HouseManager h) {
        Map<String, Object> v = houseFields(owner, h);
        if (b(input, "servants")) v.put("servant", servantValue(h.getServant()));
        return v;
    }
    static Map<String, Object> houseFields(String owner, HouseManager h) {
        List<Object> rooms = new ArrayList<>();
        Room[][][] all = h.getRooms();
        for (int z = 0; z < 4; z++) for (int x = 0; x < 8; x++) for (int y = 0; y < 8; y++) {
            Room r = all[z][x][y];
            if (r == null) continue;
            List<Object> spots = new ArrayList<>();
            for (Hotspot s : r.getHotspots()) spots.add(Arrays.asList(s.getCurrentX(), s.getCurrentY(), s.getDecorationIndex()));
            rooms.add(Arrays.asList(z, x, y, r.getProperties().name(), r.getRotation().toInteger(), spots));
        }
        return map("owner", owner, "location", h.getLocation().ordinal(), "style", h.getStyle().ordinal(), "crest", h.getCrest().ordinal(),
            "buildingMode", h.isBuildingMode(), "locked", h.isLocked(), "dungeon", h.hasDungeon(), "rooms", rooms,
            "house", h.getHouseRegion() == null ? null : h.getHouseRegion().getId(), "dungeonRegion", h.getDungeonRegion() == null ? null : h.getDungeonRegion().getId());
    }

    static Object snapshot() throws Exception {
        List<Object> houses = new ArrayList<>();
        for (Map.Entry<String, Player> e : players.entrySet()) houses.add(houseValue(e.getKey(), e.getValue().getHouseManager()));
        List<Object> regions = new ArrayList<>();
        for (Map.Entry<Integer, Region> e : new TreeMap<>(RegionManager.getRegionCache()).entrySet()) {
            Region r = e.getValue();
            if (!(r instanceof DynamicRegion)) continue;
            DynamicRegion d = (DynamicRegion) r;
            List<Object> zones = new ArrayList<>();
            for (RegionZone z : r.getRegionZones()) zones.add(Arrays.asList(labels.containsKey(z.getZone()) ? labels.get(z.getZone()) : z.getZone().getName(), bordersValue(z.getBorders())));
            List<Object> linked = new ArrayList<>();
            DynamicRegion[] l = (DynamicRegion[]) field(d, DynamicRegion.class, "linked");
            if (l != null) for (DynamicRegion x : l) linked.add(x.getId());
            String objects = objects(r), clip = clipping(r);
            step++;
            dump("step" + step + "-" + e.getKey() + "-objects.txt", objects);
            dump("step" + step + "-" + e.getKey() + "-clipping.txt", clip);
            regions.add(map("id", e.getKey(), "template", d.getRegionId(), "base", coords(r.getBaseLocation()), "borders", bordersValue(d.getBorders()),
                "build", r.isBuild(), "active", r.isActive(), "loaded", r.isLoaded(), "zones", zones, "linked", l == null ? null : linked,
                "parent", d.getParent() == null ? null : d.getParent().getId(), "objects", sha(objects), "clipping", sha(clip)));
        }
        List<Object> reserved = new ArrayList<>();
        for (ZoneBorders z : (List<ZoneBorders>) field(null, DynamicRegion.class, "RESERVED_AREAS")) reserved.add(bordersValue(z));
        List<Object> people = new ArrayList<>();
        for (Map.Entry<String, Player> e : players.entrySet()) {
            Player p = e.getValue();
            Map<String, Object> attributes = new TreeMap<>();
            for (Map.Entry<String, Object> a : p.attributeMap.entrySet()) attributes.put(a.getKey(), value(a.getValue()));
            Map<String, Object> person = map("name", e.getKey(), "location", coords(p.getLocation()), "teleport", coords(p.getProperties().teleportTarget), "attributes", attributes,
                "logout", new ArrayList<>(new TreeSet<>(p.listenerMap.keySet())), "lastScene", coords(p.lastScene));
            if (b(input, "furnish") || b(input, "servants") || b(input, "chapel") || b(input, "study") || b(input, "portal")) person.put("inventory", inventoryValue(p));
            if (b(input, "servants")) person.put("bank", new ArrayList<>(p.getBank().items.entrySet().stream().map(x -> Arrays.asList(x.getKey(), x.getValue())).collect(java.util.stream.Collectors.toList())));
            people.add(person);
        }
        return map("houses", houses, "regions", regions, "reserved", reserved, "queue", queue.size(), "players", people,
            "events", new ArrayList<>(events), "frames", new ArrayList<>(frames));
    }

    static void tick() {
        int count = queue.size();
        for (int i = 0; i < count; i++) {
            Pulse p = queue.remove(0);
            if (!p.update() && p.isRunning()) queue.add(p);
        }
    }

    static void face(Player p, int direction) throws Exception {
        Field f = Node.class.getDeclaredField("direction");
        f.setAccessible(true);
        f.set(p, Direction.get(direction));
    }

    static Player player(Map a) { return players.get(a.getOrDefault("player", "owner")); }
    static HouseManager house(Map a) { return players.get(a.getOrDefault("house", "owner")).getHouseManager(); }
    /** Moves a player's chunk membership (the scaffolding of RegionManager.move's player lists). */
    static void place(Player p, Location to) throws Exception {
        if (p.getLocation() != null) p.getLocation().getChunk().getPlayers().remove(p);
        Field f = Node.class.getDeclaredField("location");
        f.setAccessible(true);
        f.set(p, to);
        if (to != null) to.getChunk().getPlayers().add(p);
    }

    static Object act(Map a) throws Throwable {
        String op = (String) a.get("op");
        HouseManager h = house(a);
        Player p = player(a);
        switch (op) {
            case "createAt": h.createNewHouseAt(HouseLocation.values()[n(a.get("location"))]); return null;
            case "room": {
                Room r = new Room(RoomProperties.values()[n(a.get("properties"))]);
                r.configure(h.getStyle());
                r.setRotation(Direction.get(n(a.get("rotation"))));
                for (Object s : (List) a.getOrDefault("spots", Collections.emptyList())) {
                    List l = (List) s;
                    r.getHotspots()[n(l.get(0))].setDecorationIndex(n(l.get(1)));
                }
                int z = n(a.get("z"));
                h.getRooms()[z][n(a.get("x"))][n(a.get("y"))] = r;
                if (z == 3) h.setHasDungeon(true);
                return null;
            }
            case "redecorate": h.redecorate(HousingStyle.values()[n(a.get("style"))]); return null;
            case "crest": h.setCrest(CrestType.values()[n(a.get("crest"))]); return null;
            case "construct": return h.construct().getId();
            case "enterLocation": return coords(h.getEnterLocation());
            case "isLoaded": return h.isLoaded();
            case "isInHouse": return h.isInHouse(p);
            case "roomAt": { Room r = h.getRoom(location(a.get("location"))); return r == null ? null : r.getProperties().name(); }
            case "hotspotAt": {
                Hotspot s = h.getHotspot(new Scenery(n(a.get("id")), location(a.get("location"))));
                if (s == null) return null;
                return Arrays.asList(h.getRoom(location(a.get("location"))).getHotspots()).indexOf(s);
            }
            case "hasExit": return h.hasExit(n(a.get("z")), n(a.get("x")), n(a.get("y")), Direction.get(n(a.get("direction"))));
            case "preEnter": h.preEnter(p, b(a, "build")); return null;
            case "enter": h.enter(p, b(a, "build")); return null;
            case "postEnter": h.postEnter(p, b(a, "build")); return null;
            case "toggle": h.toggleBuildingMode(p, b(a, "enable")); return null;
            case "leave": HouseManager.leave(p); return null;
            case "expel": h.expelGuests(p); return null;
            case "reload": h.reload(p, b(a, "build")); return null;
            case "enterDungeon": h.enterDungeon(p); return null;
            case "arrive": {
                Location to = p.getProperties().teleportTarget;
                p.getProperties().teleportTarget = null;
                place(p, to);
                return coords(to);
            }
            case "place": place(p, location(a.get("location"))); return null;
            case "zoneEnter": return h.getZone().enter(p);
            case "zoneLeave": return h.getZone().leave(p, b(a, "logout"));
            case "zoneDeath": return h.getZone().death(p, null);
            case "zoneMove": return h.getZone().move(p, location(a.get("from")), location(a.get("to")));
            case "logout": {
                Function1 f = p.listenerMap.get((String) a.get("key"));
                if (f == null) return false;
                f.invoke(p);
                return true;
            }
            case "attr": {
                Object v = a.get("value");
                if (v instanceof Long) v = ((Long) v).intValue();
                if (v instanceof Map && ((Map) v).containsKey("long")) v = ((Number) ((Map) v).get("long")).longValue();
                if (v instanceof Map && ((Map) v).containsKey("house")) v = players.get(((Map) v).get("house")).getHouseManager();
                if (v == null) p.attributeMap.remove(a.get("key")); else p.attributeMap.put((String) a.get("key"), v);
                return null;
            }
            case "option": return buildOption.handle(p, object(a), (String) a.get("option"));
            case "button": {
                kotlin.jvm.functions.Function6 f = (kotlin.jvm.functions.Function6) interfaces.get(n(a.getOrDefault("interface", 396L)));
                return f.invoke(p, new core.game.component.Component(n(a.getOrDefault("interface", 396L))), 0, n(a.get("button")), n(a.getOrDefault("slot", 0L)), -1);
            }
            case "servant": {
                if (a.get("type") == null) { h.setServant(null); return null; }
                Servant s = new Servant(ServantType.values()[n(a.get("type"))]);
                if (a.containsKey("uses")) s.setUses(n(a.get("uses")));
                if (a.containsKey("item")) { List l = (List) a.get("item"); s.setItem(new core.game.node.item.Item(n(l.get(0)), n(l.get(1)))); }
                if (a.containsKey("greet")) s.setGreet(b(a, "greet"));
                h.setServant(s);
                return null;
            }
            case "npc": { core.game.node.entity.npc.NPC npc = new core.game.node.entity.npc.NPC(n(a.get("id"))); npcs.put((String) a.get("label"), npc); return npc.getName(); }
            case "talk": { core.game.node.entity.npc.NPC npc = npcArg(a, h); return p.getDialogueInterpreter().open(npc.getId(), npc); }
            case "useWith": {
                core.game.node.Node with = npcArg(a, h);
                return useHandler.handle(new core.game.interaction.NodeUsageEvent(p, 0, a.containsKey("item") ? new core.game.node.item.Item(n(a.get("item"))) : null, with));
            }
            case "useOn": {
                // UseWithHandler.run: the object's handlers, the first whose items allow the used one.
                Scenery o = object(a);
                int item = n(a.get("item"));
                for (core.game.interaction.UseWithHandler u : objectHandlers) {
                    for (int allowed : u.getAllowed()) if (allowed == item) return u.handle(new core.game.interaction.NodeUsageEvent(p, 0, new core.game.node.item.Item(item), o));
                }
                return null;
            }
            case "interact": {
                Scenery o = object(a);
                kotlin.jvm.functions.Function2 f = (kotlin.jvm.functions.Function2) listeners.get("SCENERY|" + o.getId() + "|" + a.get("option"));
                return f == null ? null : f.invoke(p, o);
            }
            case "face": face(p, n(a.get("direction"))); return null;
            case "door": {
                // The option handler on the scenery's definition (ConstructionDoorPlugin's "option:<name>").
                Scenery o = object(a);
                String option = (String) a.get("option");
                Object handler = core.cache.def.impl.SceneryDefinition.forId(o.getId()).getHandlers().get("option:" + option);
                return handler == null ? null : ((core.game.interaction.OptionHandler) handler).handle(p, o, option);
            }
            case "town": {
                // The option handler on the portal's definition (PortalOptionPlugin's "option:<name>"), the portal a new
                // Scenery of the id at the location.
                int id = n(a.get("id"));
                String option = (String) a.get("option");
                Object handler = core.cache.def.impl.SceneryDefinition.forId(id).getHandlers().get("option:" + option);
                return handler == null ? null : ((core.game.interaction.OptionHandler) handler).handle(p, new Scenery(id, location(a.get("location"))), option);
            }
            case "item": {
                // InteractionListeners.run of an `on(ITEM)` handler: a new Item of the id.
                int id = n(a.get("id"));
                kotlin.jvm.functions.Function2 f = (kotlin.jvm.functions.Function2) listeners.get("ITEM|" + id + "|" + a.get("option"));
                return f == null ? null : f.invoke(p, new core.game.node.item.Item(id));
            }
            case "input": {
                // The input prompt's answer: the kept handler, once.
                kotlin.jvm.functions.Function1<Object, kotlin.Unit> f = inputHandler;
                if (f == null) return null;
                inputHandler = null;
                f.invoke(a.get("value"));
                return true;
            }
            case "file": {
                // PacketProcessor's ContinueOption into the interpreter's handle (the open DialogueFile's).
                if (p.getDialogueInterpreter().file == null) return null;
                p.getDialogueInterpreter().handle(0, n(a.get("button")));
                return true;
            }
            case "storage": {
                // The player's POH storage state: each family's stored ids, the non-empty families.
                Map<String, Object> out = new TreeMap<>();
                for (content.global.skill.construction.decoration.pohstorage.StorableFamily f : content.global.skill.construction.decoration.pohstorage.StorableFamily.values()) {
                    List<Integer> ids = p.getPOHStorageState().getContainer(f).getItems();
                    if (!ids.isEmpty()) out.put(f.name(), new ArrayList<Object>(ids));
                }
                return out;
            }
            case "minute": minute = n(a.get("value")); return null;
            case "stopPulses": {
                // PulseManager.clear: the player's running pulses (here: those of the named class) stopped.
                int stopped = 0;
                for (Pulse q : new ArrayList<>(queue)) {
                    if (q.getClass().getName().equals(a.get("class"))) { queue.remove(q); q.stop(); stopped++; }
                }
                return stopped;
            }
            case "bank": p.getBank().items.put(n(a.get("id")), n(a.get("amount"))); return null;
            case "dialogue": {
                core.game.dialogue.DialoguePlugin d = dialogue;
                if (d == null) return null;
                if (!b(input, "rooms") && !b(input, "servants") && !b(input, "portal") && !b(input, "stairs") && !b(input, "benches")) dialogue = null;
                return d.handle(0, n(a.get("button")));
            }
            case "action": {
                // PacketProcessor's ContinueOption with no open dialogue: the first action, with the child id.
                if (dialogue != null) return null;
                java.util.List<core.game.dialogue.DialogueAction> l = p.getDialogueInterpreter().actions;
                if (l.isEmpty()) return false;
                l.remove(0).handle(p, n(a.get("button")));
                return true;
            }
            case "take": p.getInventory().remove(new core.game.node.item.Item(n(a.get("id")), n(a.getOrDefault("amount", 1L)))); return null;
            case "give": p.getInventory().add(new core.game.node.item.Item(n(a.get("id")), n(a.getOrDefault("amount", 1L)))); return null;
            case "level": p.getSkills().level = n(a.get("level")); return null;
            case "objectAt": { Scenery o = object(a); return o == null ? null : value(o); }
            case "decorationOf": { Decoration d = Decoration.getDecoration(p, object(a)); return d == null ? null : d.name(); }
            case "tick": for (int i = 0; i < n(a.get("count")); i++) { tick(); if (b(input, "workshop") || b(input, "kitchen") || b(input, "halls")) workshopTick(); } return queue.size();
            case "use": {
                // InteractionListeners.run of an onUseWith(SCENERY) handler: the object's, if it allows the item.
                Scenery o = object(a);
                Object[] l = (Object[]) listeners.get("USE|SCENERY|" + o.getId());
                if (l == null) return null;
                int item = n(a.get("item"));
                for (int allowed : (int[]) l[0]) if (allowed == item) return ((kotlin.jvm.functions.Function3) l[1]).invoke(p, new core.game.node.item.Item(item), o);
                return null;
            }
            case "close": {
                kotlin.jvm.functions.Function2 f = (kotlin.jvm.functions.Function2) closeListeners.get(n(a.get("interface")));
                return f == null ? null : f.invoke(p, new core.game.component.Component(n(a.get("interface"))));
            }
            default: throw new AssertionError(a);
        }
    }

    static String error(Throwable t) {
        if (t instanceof InvocationTargetException) return error(t.getCause());
        if (t instanceof Failure) return "Failure";
        if (t instanceof NullPointerException) return "Null";
        if (t instanceof ArrayIndexOutOfBoundsException) return "Index";
        if (t instanceof IndexOutOfBoundsException) return "Index";
        if (t instanceof IllegalArgumentException) return "IllegalArgument";
        throw new AssertionError("unexpected original exception", t);
    }

    static void setup(Map c) throws Exception {
        events = new ArrayList<>(); frames = new ArrayList<>(); queue = new ArrayList<>(); players = new TreeMap<>();
        plugins = new ArrayList<>(); interfaces = new HashMap<>(); dialogue = null; randoms = 0; buildOption = null;
        useHandler = null; npcs = new TreeMap<>(); openListeners = new HashMap<>(); objectHandlers = new ArrayList<>(); listeners = new TreeMap<>();
        closeListeners = new HashMap<>(); scripts = new ArrayList<>(); moves = new ArrayList<>(); timers = new TreeMap<>(); timerEntity = null;
        inputHandler = null; labels = new IdentityHashMap<>(); answerCalls = new HashMap<>(); session = new core.net.IoSession(); copies = 0; step = 0; minute = 0;
        Map defs = (Map) cache.get("definitions");
        for (Object id : new TreeSet<Object>(defs.keySet())) {
            int k = Integer.parseInt((String) id);
            SceneryDefinition.getDefinitions().put(k, SceneryDefinition.parseDefinition(k, ByteBuffer.wrap(bytes((String) defs.get(id)))));
        }
        Map keys = (Map) cache.get("keys");
        for (Object id : keys.keySet()) {
            List v = (List) keys.get(id);
            XteaParser.Companion.getREGION_XTEA().put(Integer.parseInt((String) id), new int[] { n(v.get(0)), n(v.get(1)), n(v.get(2)), n(v.get(3)) });
        }
        for (Object raw : (List) c.get("players")) {
            Map m = (Map) raw;
            Player p = new Player((String) m.get("name"), null);
            p.house = new HouseManager();
            labels.put(p.house, "house:" + m.get("name"));
            labels.put(p.house.getZone(), "zone:" + m.get("name"));
            players.put(p.getName(), p);
            place(p, location(m.get("location")));
            if (m.containsKey("level")) p.getSkills().level = n(m.get("level"));
            p.adminFlag = b(m, "admin"); p.staffFlag = b(m, "staff");
            if (m.containsKey("male")) p.maleFlag = b(m, "male");
            if (m.containsKey("ironman")) p.ironmanMode = (String) m.get("ironman");
            if (m.containsKey("direction")) face(p, n(m.get("direction")));
            if (m.containsKey("spellbook")) p.spellBook = n(m.get("spellbook"));
            p.peaches = b(m, "peaches");
            for (Object w : (List) m.getOrDefault("equipment", Collections.emptyList())) p.wornObject.ids.add(n(w));
            for (Object e : ((Map) m.getOrDefault("attributes", Collections.emptyMap())).entrySet()) {
                Map.Entry en = (Map.Entry) e;
                p.attributeMap.put((String) en.getKey(), en.getValue());
            }
            for (Object e : ((Map) m.getOrDefault("bank", Collections.emptyMap())).entrySet()) {
                Map.Entry en = (Map.Entry) e;
                p.getBank().items.put(Integer.parseInt((String) en.getKey()), n(en.getValue()));
            }
            for (Object item : (List) m.getOrDefault("inventory", Collections.emptyList())) {
                List l = (List) item;
                p.getInventory().add(new core.game.node.item.Item(n(l.get(0)), n(l.get(1))));
            }
        }
        if (b(c, "furnish")) {
            try { buildOption = (BuildOptionPlugin) new BuildOptionPlugin().newInstance(null); } catch (Throwable t) { throw new RuntimeException(t); }
            new ConstructionInterface().defineInterfaceListeners();
            if (b(c, "rooms")) { plugins.add(new BuildRoomDialogue()); plugins.add(new RemovalDialogue()); }
        }
        if (b(c, "chapel")) {
            try {
                new content.global.skill.construction.decoration.chapel.BoneOfferPlugin().newInstance(null);
                new content.global.skill.construction.decoration.chapel.ShieldBlessingPlugin().newInstance(null);
            } catch (Throwable t) { throw new RuntimeException(t); }
            new content.global.skill.construction.decoration.chapel.BurnerListener().defineListeners();
        }
        if (b(c, "study")) {
            try {
                new content.global.skill.construction.decoration.study.LecternPlugin().newInstance(null);
                new content.global.skill.construction.decoration.study.TelescopePlugin().newInstance(null);
            } catch (Throwable t) { throw new RuntimeException(t); }
            new content.global.skill.construction.decoration.study.LecternPlugin.TeleTabInterface().defineInterfaceListeners();
        }
        if (b(c, "guide")) {
            Map answers = (Map) c.getOrDefault("answers", Collections.emptyMap());
            core.game.world.GameSettings settings = new core.game.world.GameSettings("2009Scape", b(answers, "devMode"));
            settings.setBeta(b(answers, "beta"));
            core.game.world.GameWorld.setSettings(settings);
            new ConstructionGuideBook().defineListeners();
        }
        if (b(c, "town")) {
            try { new PortalOptionPlugin().newInstance(null); } catch (Throwable t) { throw new RuntimeException(t); }
        }
        if (b(c, "portal")) {
            try { new content.global.skill.construction.decoration.portalchamber.PortalChamberPlugin().newInstance(null); } catch (Throwable t) { throw new RuntimeException(t); }
            definePlugin(new content.global.skill.construction.decoration.portalchamber.PortalChamberDialogue(null));
        }
        if (b(c, "workshop")) {
            content.global.skill.construction.decoration.workshop.WorkbenchListeners w = new content.global.skill.construction.decoration.workshop.WorkbenchListeners();
            w.defineListeners();
            w.defineInterfaceListeners();
            new content.global.skill.construction.FlatpackListener().defineListeners();
        }
        if (b(c, "stairs")) {
            try { new content.global.skill.construction.decoration.StaircasePlugin().newInstance(null); } catch (Throwable t) { throw new RuntimeException(t); }
            if (!b(c, "rooms")) plugins.add(new RemovalDialogue());
        }
        if (b(c, "seats")) {
            try {
                new content.global.skill.construction.decoration.ChairBenchPlugin().newInstance(null);
                new content.global.skill.construction.decoration.FireplacePlugin().newInstance(null);
            } catch (Throwable t) { throw new RuntimeException(t); }
        }
        if (b(c, "bedroom")) {
            try {
                new content.global.skill.construction.decoration.bedroom.ClockPlugin().newInstance(null);
                new content.global.skill.construction.decoration.bedroom.ShavingStandHandler().newInstance(null);
                new content.global.skill.construction.decoration.bedroom.WardrobeHandler().newInstance(null);
                new content.global.skill.construction.decoration.combatroom.CombatRing().newInstance(null);
            } catch (Throwable t) { throw new RuntimeException(t); }
        }
        if (b(c, "kitchen")) {
            new content.global.skill.construction.decoration.kitchen.BeerBarrelInteraction().defineListeners();
            new content.global.skill.construction.decoration.kitchen.LarderListener().defineListeners();
            new content.global.skill.construction.decoration.kitchen.ShelfListener().defineListeners();
            new content.global.skill.construction.decoration.kitchen.StoveInteraction().defineListeners();
        }
        if (b(c, "storage")) {
            if (core.game.world.GameWorld.getSettings() == null) core.game.world.GameWorld.setSettings(new core.game.world.GameSettings("2009Scape", false));
            try { new content.global.skill.construction.decoration.pohstorage.StorageOptionPlugin().newInstance(null); } catch (Throwable t) { throw new RuntimeException(t); }
            new content.global.skill.construction.decoration.pohstorage.StorageInterface().defineInterfaceListeners();
        }
        if (b(c, "halls")) {
            new content.global.skill.construction.decoration.questhall.MountedGlory().defineListeners();
            new content.global.skill.construction.decoration.skillhall.MountedCockatriceHead().defineListeners();
        }
        if (b(c, "benches")) {
            try {
                new content.global.skill.construction.decoration.workshop.ToolsPlugin().newInstance(null);
                new content.global.skill.construction.decoration.workshop.ClockmakersBenchPlugin().newInstance(null);
                new content.global.skill.construction.decoration.workshop.ArmourStand().newInstance(null);
            } catch (Throwable t) { throw new RuntimeException(t); }
            definePlugin(new content.global.skill.construction.decoration.workshop.ArmourStand.RepairDialogue(null));
            new content.global.skill.construction.decoration.workshop.EaselListener().defineListeners();
        }
        if (b(c, "doors")) {
            try { new content.global.skill.construction.decoration.ConstructionDoorPlugin().newInstance(null); } catch (Throwable t) { throw new RuntimeException(t); }
        }
        if (b(c, "servants")) {
            try { new content.global.skill.construction.npc.HouseServantPlugin().newInstance(null); } catch (Throwable t) { throw new RuntimeException(t); }
        }
    }

    // ------------------------------------------------------------------ the real cache regions
    static Map cacheRegion(int id) { return (Map) ((Map) cache.get("regions")).get(Integer.toString(id)); }
    static Set<String> missing = new TreeSet<>();
    public static int archive(String s) {
        int split = s.indexOf('_');
        int x = Integer.parseInt(s.substring(1, split)), y = Integer.parseInt(s.substring(split + 1));
        Map r = cacheRegion(x << 8 | y);
        if (r == null) {
            if (Boolean.getBoolean("oracle.discover")) { missing.add(s); return -1; }
            throw new Error("Unsupplied cache region " + s);
        }
        return n(r.get(s.charAt(0) == 'm' ? "mapGroup" : "landGroup"));
    }
    static byte[] cacheBytes(int group, String kind) {
        for (Object v : ((Map) cache.get("regions")).values()) {
            Map r = (Map) v;
            if (n(r.get(kind + "Group")) == group) { String s = (String) r.get(kind); return s == null ? null : bytes(s); }
        }
        throw new AssertionError("Unsupplied cache group " + group);
    }
    public static byte[] mapBytes(int group) { return cacheBytes(group, "map"); }
    public static byte[] landBytes(int group) { return cacheBytes(group, "land"); }

    public static String runCase(String line) throws Exception {
        cache = (Map) System.getProperties().get("oracle.cacheMap");
        if (cache == null) {
            cache = (Map) new JSONParser().parse(new String(Files.readAllBytes(Paths.get(System.getProperty("oracle.cache"))), StandardCharsets.UTF_8));
            System.getProperties().put("oracle.cacheMap", cache);
        }
        JSONObject c = (JSONObject) new JSONParser().parse(line);
        input = c;
        setup(c);
        PrintStream err = System.err;
        System.setErr(new PrintStream(new ByteArrayOutputStream(), true) {
            @Override public void println(Object x) {
                String s = String.valueOf(x);
                if (s.contains("Unsupplied cache region")) throw new AssertionError(s);
                if (!s.startsWith("\t") && !s.startsWith("Caused by")) events.add(Arrays.asList("stackTrace"));
            }
        });
        List<Object> out = new ArrayList<>();
        try {
            for (Object raw : (List) c.get("ops")) {
                Map a = (Map) raw;
                events.clear(); frames.clear();
                Map<String, Object> result = new TreeMap<>();
                try {
                    result.put("value", act(a));
                } catch (Throwable t) {
                    result.put("error", error(t));
                }
                Map<String, Object> s = (Map<String, Object>) snapshot();
                s.put("result", result);
                out.add(s);
            }
        } finally {
            System.setErr(err);
        }
        if (Boolean.getBoolean("oracle.discover")) {
            List<Object> m = new ArrayList<>(missing);
            return JSONValue.toJSONString(m);
        }
        c.put("expected", out);
        StringWriter w = new StringWriter();
        JSONValue.writeJSONString(c, w);
        return w.toString();
    }
}
