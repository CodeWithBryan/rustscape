package oracle;

import content.minigame.pestcontrol.PCLanderZone;
import content.minigame.pestcontrol.PCIslandZone;
import content.minigame.pestcontrol.PCObjectHandler;
import content.minigame.pestcontrol.PCPortalNPC;
import content.minigame.pestcontrol.PestControlActivityPlugin;
import content.minigame.pestcontrol.PestControlSession;
import content.minigame.pestcontrol.PestControlSquire;
import content.minigame.pestcontrol.VoidSealPlugin;
import content.minigame.pestcontrol.monsters.PCShifterNPC;
import content.minigame.pestcontrol.monsters.PCSpinnerNPC;
import core.game.activity.ActivityManager;
import core.game.activity.ActivityPlugin;
import core.game.node.Node;
import core.game.node.entity.Entity;
import core.game.node.entity.combat.BattleState;
import core.game.node.entity.combat.CombatStyle;
import core.game.node.entity.npc.NPC;
import core.game.node.entity.player.Player;
import core.game.node.item.Item;
import core.game.node.scenery.Scenery;
import core.game.system.task.Pulse;
import core.game.world.map.Location;
import java.io.BufferedReader;
import java.io.InputStreamReader;
import java.io.PrintStream;
import java.lang.reflect.Field;
import java.lang.reflect.Modifier;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.List;
import java.util.PriorityQueue;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;
import org.json.simple.parser.JSONParser;

/**
 * Drives the unmodified Pest Control classes over the recording world (W), one JSON case per line. Each operation's
 * result carries its value (or the exception's simple class name), its trace and a snapshot of the package's state:
 * each activity's ticks, waiting queue (heap order) and sessions, each session's fields, and each package NPC's fields.
 */
public final class Oracle {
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

    static final String[] BOATS = { "pest control novice", "pest control intermediate", "pest control veteran" };

    @SuppressWarnings("unchecked")
    private static JSONArray run(JSONObject c) throws Throwable {
        W.reset((JSONObject) c.get("state"));
        JSONArray results = new JSONArray();
        for (Object o : (JSONArray) c.get("ops")) {
            JSONObject op = (JSONObject) o;
            W.trace = new JSONArray();
            JSONObject result = new JSONObject();
            try {
                result.put("result", W.show(step(op)));
            } catch (RuntimeException e) {
                result.put("throws", e.getClass().getSimpleName());
            }
            result.put("trace", W.trace);
            W.trace = new JSONArray();
            result.put("state", snapshot());
            results.add(result);
        }
        return results;
    }

    static int num(JSONObject op, String key) { return ((Number) op.get(key)).intValue(); }
    static Player player(Object h) {
        for (Player p : W.players) if (p.handle.equals(h)) return p;
        return null;
    }
    static NPC npc(Object h) {
        for (NPC n : W.npcs) if (n.handle.equals(h)) return n;
        return null;
    }
    static Entity entity(Object h) {
        if (h == null) return null;
        Player p = player(h);
        return p != null ? p : npc(h);
    }
    static ActivityPlugin activity(Object boat) { return W.activities.get(BOATS[((Number) boat).intValue()]); }
    static PestControlSession session(Object k) {
        int i = ((Number) k).intValue();
        for (NPC n : W.npcs) {
            Object s = n.getExtension(PestControlSession.class);
            if (s != null && W.regions.indexOf(((PestControlSession) s).getRegion()) == i) return (PestControlSession) s;
        }
        for (Player p : W.players) {
            Object s = p.getExtension(PestControlSession.class);
            if (s != null && W.regions.indexOf(((PestControlSession) s).getRegion()) == i) return (PestControlSession) s;
        }
        return null;
    }
    /** [id, x, y, type, rotation], local to region "region" when it is given; the world's equal scenery if it holds one. */
    static Scenery object(JSONObject op) {
        JSONArray a = (JSONArray) op.get("object");
        int bx = 0, by = 0;
        if (op.get("region") != null) {
            Location b = W.regions.get(num(op, "region")).getBaseLocation();
            bx = b.getX();
            by = b.getY();
        }
        Scenery s = W.scenery(a, bx, by);
        int i = W.objects.indexOf(s);
        return i >= 0 ? W.objects.get(i) : s;
    }
    static Location loc(Object o) { return o == null ? null : W.loc((JSONArray) o); }

    @SuppressWarnings("unchecked")
    private static Object step(JSONObject op) throws Throwable {
        switch ((String) op.get("op")) {
            case "boot":
                ActivityManager.register(new PestControlActivityPlugin());
                return null;
            case "tick":
                for (int n = 0; n < num(op, "n"); n++) {
                    W.ticks++;
                    for (Pulse p : new ArrayList<>(W.pulses)) {
                        if (p.pulse()) W.pulses.remove(p);
                    }
                }
                return null;
            case "start":
                return ActivityManager.start(player(op.get("player")), BOATS[num(op, "boat")], false);
            case "leave":
                return activity(op.get("boat")).leave(player(op.get("player")), Boolean.TRUE.equals(op.get("logout")));
            case "activityDeath":
                return activity(op.get("boat")).death(player(op.get("player")), null);
            case "end":
                ((PestControlActivityPlugin) session(op.get("session")).getActivity()).end(session(op.get("session")), Boolean.TRUE.equals(op.get("success")));
                return null;
            case "update":
                return session(op.get("session")).update();
            case "zeal":
                session(op.get("session")).addZealGained(player(op.get("player")), num(op, "amount"));
                return null;
            case "shield":
                session(op.get("session")).removePortalShield(num(op, "index"));
                return null;
            case "message":
                session(op.get("session")).sendMessage((String) op.get("text"));
                return null;
            case "addNpc":
                return session(op.get("session")).addNPC(NPC.create(num(op, "id"), loc(op.get("loc"))));
            case "object":
                return ((PCObjectHandler) W.plugins.get("PCObjectHandler")).handle(player(op.get("player")), object(op), (String) op.get("option"));
            case "secondDoor":
                return PCObjectHandler.getSecondDoor(object(op));
            case "landerInteract":
                return ((PCLanderZone) W.plugins.get("PCLanderZone")).interact(player(op.get("player")), new Scenery(num(op, "id"), Location.create(0, 0, 0), 10, 0), null);
            case "landerTeleport":
                return ((PCLanderZone) W.plugins.get("PCLanderZone")).teleport(player(op.get("player")), num(op, "type"), null);
            case "landerLeave":
                return ((PCLanderZone) W.plugins.get("PCLanderZone")).leave(player(op.get("player")), Boolean.TRUE.equals(op.get("logout")));
            case "islandDeath":
                return ((PCIslandZone) W.plugins.get("PCIslandZone")).death(entity(op.get("player")), null);
            case "squire": {
                Object h = op.get("npc");
                Node n = h instanceof String ? npc(h) : NPC.create(3781, loc(h));
                return ((PestControlSquire) W.plugins.get("PestControlSquire")).handle(player(op.get("player")), n, (String) op.get("option"));
            }
            case "seal":
                return ((VoidSealPlugin) W.plugins.get("VoidSealPlugin")).handle(player(op.get("player")), new Item(num(op, "item"), 1, num(op, "slot")), (String) op.get("option"));
            case "npcTick":
                npc(op.get("npc")).tick();
                return null;
            case "impact": {
                JSONArray hits = (JSONArray) op.get("hits");
                JSONArray after = (JSONArray) op.get("superHits");
                W.superHits = after == null ? null : new int[] {((Number) after.get(0)).intValue(), ((Number) after.get(1)).intValue()};
                try {
                    npc(op.get("npc")).onImpact(entity(op.get("by")), hits == null ? null : new BattleState(((Number) hits.get(0)).intValue(), ((Number) hits.get(1)).intValue()));
                } finally {
                    W.superHits = null;
                }
                return null;
            }
            case "finalize":
                npc(op.get("npc")).finalizeDeath(entity(op.get("killer")));
                return null;
            case "commence":
                npc(op.get("npc")).commenceDeath(null);
                return null;
            case "attackable":
                return npc(op.get("npc")).isAttackable(entity(op.get("by")), CombatStyle.MELEE, false);
            case "stacking":
                return npc(op.get("npc")).shouldPreventStacking(entity(op.get("mover")));
            case "spawn":
                ((PCPortalNPC) npc(op.get("npc"))).spawnNPCs();
                return null;
            case "heal":
                ((PCSpinnerNPC) npc(op.get("npc"))).heal();
                return null;
            case "explode":
                ((PCSpinnerNPC) npc(op.get("npc"))).explode();
                return null;
            case "shifterTeleport":
                PCShifterNPC.teleport(op.get("session") == null ? null : session(op.get("session")), npc(op.get("npc")), loc(op.get("dest")));
                return null;
            case "set":
                set(op);
                return null;
            default:
                throw new IllegalStateException("unknown op " + op.get("op"));
        }
    }

    /** Changes the world's state: a player's or NPC's fields, a region's activity, the ticks, a session's ticks. */
    static void set(JSONObject op) throws Throwable {
        if (op.get("ticks") != null) W.ticks = num(op, "ticks");
        if (op.get("region") != null) W.regions.get(num(op, "region")).active = Boolean.TRUE.equals(op.get("active"));
        if (op.get("sessionTicks") != null) {
            JSONArray a = (JSONArray) op.get("sessionTicks");
            field(session(a.get(0)), "ticks").setInt(session(a.get(0)), ((Number) a.get(1)).intValue());
        }
        if (op.get("activityTicks") != null) {
            JSONArray a = (JSONArray) op.get("activityTicks");
            field(activity(a.get(0)), "ticks").setInt(activity(a.get(0)), ((Number) a.get(1)).intValue());
        }
        Entity e = entity(op.get("entity"));
        if (e == null) return;
        if (op.get("loc") != null) setLoc(e, loc(op.get("loc")));
        if (op.get("active") != null) e.active = Boolean.TRUE.equals(op.get("active"));
        if (op.get("lifepoints") != null) e.getSkills().lifepoints = num(op, "lifepoints");
        if (op.get("inCombat") != null) e.attributes.put("@inCombat", op.get("inCombat"));
        if (op.get("dead") != null) e.attributes.put("@dead", op.get("dead"));
        if (op.get("attacking") != null) e.getProperties().getCombatPulse().attacking = Boolean.TRUE.equals(op.get("attacking"));
        if (op.get("victim") != null) e.getProperties().getCombatPulse().victim = entity(op.get("victim"));
        if (op.get("pulseRunning") != null) e.getPulseManager().running = Boolean.TRUE.equals(op.get("pulseRunning"));
        if (op.get("connected") != null) ((Player) e).connected = Boolean.TRUE.equals(op.get("connected"));
        if (op.get("attr") != null) {
            JSONArray a = (JSONArray) op.get("attr");
            e.attributes.put((String) a.get(0), ((Number) a.get(1)).intValue());
        }
    }
    static void setLoc(Entity e, Location l) throws Throwable {
        Field f = Node.class.getDeclaredField("location");
        f.setAccessible(true);
        f.set(e, l);
    }

    static Field field(Object o, String name) throws Throwable {
        for (Class<?> c = o.getClass(); c != null; c = c.getSuperclass()) {
            try {
                Field f = c.getDeclaredField(name);
                f.setAccessible(true);
                return f;
            } catch (NoSuchFieldException ignored) {
            }
        }
        throw new NoSuchFieldException(name);
    }

    @SuppressWarnings("unchecked")
    private static JSONObject snapshot() throws Throwable {
        JSONObject s = new JSONObject();
        JSONArray activities = new JSONArray();
        for (String name : BOATS) {
            ActivityPlugin a = W.activities.get(name);
            if (a == null) continue;
            JSONArray row = new JSONArray();
            row.add(field(a, "ticks").getInt(a));
            row.add(W.show(java.util.Arrays.asList(((PriorityQueue<?>) field(a, "waitingPlayers").get(a)).toArray())));
            row.add(W.show(field(a, "sessions").get(a)));
            activities.add(row);
        }
        s.put("activities", activities);
        JSONArray sessions = new JSONArray();
        for (int k = 0; k < W.regions.size(); k++) {
            PestControlSession x = session(k);
            if (x == null) {
                sessions.add(null);
                continue;
            }
            JSONArray row = new JSONArray();
            row.add(x.getTicks());
            row.add(x.isActive());
            row.add(W.show(field(x, "ids").get(x)));
            row.add(W.show(x.getSquire()));
            row.add(W.show(x.getPortals()));
            row.add(W.show(x.getAportals()));
            row.add(W.show(x.getBarricades()));
            sessions.add(row);
        }
        s.put("sessions", sessions);
        JSONObject npcs = new JSONObject();
        for (NPC n : W.npcs) {
            if (!n.getClass().getName().startsWith("content.")) continue;
            JSONObject f = new JSONObject();
            f.put("class", n.getClass().getSimpleName());
            for (Field fd : n.getClass().getDeclaredFields()) {
                if (Modifier.isStatic(fd.getModifiers()) || fd.getName().equals("brawlers")) continue;
                fd.setAccessible(true);
                f.put(fd.getName(), W.show(fd.get(n)));
            }
            npcs.put(n.handle, f);
        }
        s.put("npcs", npcs);
        return s;
    }
}
