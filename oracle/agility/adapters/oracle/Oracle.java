package oracle;

import content.global.skill.agility.AgilityCourse;
import content.global.skill.agility.AgilityHandler;
import content.global.skill.agility.BarbarianOutpostCourse;
import content.global.skill.agility.GnomeStrongholdCourse;
import content.global.skill.agility.WildernessCourse;
import content.global.skill.agility.brimhaven.BrimhavenArena;
import content.global.skill.agility.brimhaven.BrimhavenCourse;
import content.global.handlers.iface.AgilityTicketInterface;
import content.global.skill.agility.pyramid.AgilityPyramidCourse;
import content.global.skill.agility.pyramid.AgilityPyramidZone;
import content.global.skill.agility.pyramid.MovingBlockNPC;
import core.game.node.entity.impl.Animator.Priority;
import core.game.node.entity.player.Player;
import core.game.node.scenery.Scenery;
import core.game.world.map.Direction;
import core.game.world.map.Location;
import core.game.world.update.flag.context.Animation;
import java.io.BufferedReader;
import java.io.InputStreamReader;
import java.io.PrintStream;
import java.lang.reflect.Method;
import java.nio.charset.StandardCharsets;
import java.util.Random;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;
import org.json.simple.parser.JSONParser;

/** Drives the unmodified agility sources over the recording world, one JSON case per line. */
public final class Oracle {
    private static GnomeStrongholdCourse course;
    private static BarbarianOutpostCourse barbarian;
    private static WildernessCourse wilderness;
    private static AgilityPyramidCourse pyramid;
    private static AgilityPyramidZone zone;
    private static BrimhavenCourse brim;
    private static BrimhavenArena arena;
    private static AgilityTicketInterface tickets;
    /** AgilityPyramidZone.LOCATION_TRAPS as RollingBlock.BlockSets' static block made it. */
    private static java.util.Map<Location, core.game.system.task.MovementHook> pristineTraps;
    private static Random random;
    private static final java.io.ByteArrayOutputStream PRINTED = new java.io.ByteArrayOutputStream();
    /** The listener object the case's "listener_define" made. */
    private static Object listener;

    public static void main(String[] args) throws Throwable {
        JSONParser parser = new JSONParser();
        java.lang.reflect.Field holder = Class.forName("java.lang.Math$RandomNumberGeneratorHolder").getDeclaredField("randomNumberGenerator");
        holder.setAccessible(true);
        random = (Random) holder.get(null);
        BufferedReader in = new BufferedReader(new InputStreamReader(System.in, StandardCharsets.UTF_8));
        PrintStream out = new PrintStream(System.out, false, "UTF-8");
        // What the sources print (WallGrappleInterfaceImpl's "Panic") is recorded, not written among the cases.
        System.setOut(new PrintStream(PRINTED, true, "UTF-8"));
        for (String line; (line = in.readLine()) != null; ) {
            if (line.isEmpty()) continue;
            JSONObject c = (JSONObject) parser.parse(line);
            c.put("expected", run(c));
            out.println(c.toJSONString());
        }
        out.flush();
    }

    @SuppressWarnings("unchecked")
    private static JSONArray run(JSONObject c) throws Throwable {
        W.state = (JSONObject) new JSONParser().parse(((JSONObject) c.get("state")).toJSONString());
        W.player = new Player();
        W.npcs.clear();
        W.pulses.clear();
        W.extension = null;
        W.handlers.clear();
        W.scripts.clear();
        W.listeners.clear();
        listener = null;
        // The course's statics: USED_PIPES and TRAINERS start empty in each case.
        java.lang.reflect.Field companion = GnomeStrongholdCourse.class.getDeclaredField("USED_PIPES");
        companion.setAccessible(true);
        int[] pipes = (int[]) companion.get(null);
        pipes[0] = 0;
        pipes[1] = 0;
        java.lang.reflect.Field trainers = GnomeStrongholdCourse.class.getDeclaredField("TRAINERS");
        trainers.setAccessible(true);
        Object[] npcs = (Object[]) trainers.get(null);
        java.util.Arrays.fill(npcs, null);
        java.lang.reflect.Field rope = BarbarianOutpostCourse.class.getDeclaredField("ropeDelay");
        rope.setAccessible(true);
        rope.setInt(null, 0);
        java.lang.reflect.Field wildRope = WildernessCourse.class.getDeclaredField("ropeDelay");
        wildRope.setAccessible(true);
        wildRope.setInt(null, 0);
        restoreStaticAnimations();
        // The traps map is static: each case starts with the rolling blocks' entries only (the moving blocks' are
        // put by the NPCs a case makes).
        if (pristineTraps == null) {
            content.global.skill.agility.pyramid.RollingBlock.BlockSets.values();
            pristineTraps = new java.util.HashMap<>(AgilityPyramidZone.LOCATION_TRAPS);
        }
        AgilityPyramidZone.LOCATION_TRAPS.clear();
        AgilityPyramidZone.LOCATION_TRAPS.putAll(pristineTraps);
        // BrimhavenArena's statics: LOCATION_TRAPS empty, DISPENSERS null and sawBladeActive false in each case.
        java.lang.reflect.Field traps = BrimhavenArena.class.getDeclaredField("LOCATION_TRAPS");
        traps.setAccessible(true);
        ((java.util.Map<?, ?>) traps.get(null)).clear();
        java.lang.reflect.Field dispensers = BrimhavenArena.class.getDeclaredField("DISPENSERS");
        dispensers.setAccessible(true);
        java.util.Arrays.fill((Object[]) dispensers.get(null), null);
        BrimhavenArena.sawBladeActive = false;
        W.randomized = 0;
        core.tools.RandomFunction.drawn = 0;
        W.resetStore();
        W.locals();
        skullball = null;
        // Kotlin's Random.Default (ThreadLocalRandom) starts from the case's "tlrSeed" when it has one.
        if (W.state.get("tlrSeed") != null) {
            java.util.concurrent.ThreadLocalRandom.current();
            U.putLong(Thread.currentThread(), SEED, ((Number) W.state.get("tlrSeed")).longValue());
        }
        random.setSeed(((Number) W.state.get("seed")).longValue());
        course = new GnomeStrongholdCourse();
        barbarian = new BarbarianOutpostCourse();
        wilderness = new WildernessCourse();
        pyramid = new AgilityPyramidCourse();
        zone = new AgilityPyramidZone();
        brim = new BrimhavenCourse();
        arena = new BrimhavenArena();
        tickets = new AgilityTicketInterface();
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
            if (PRINTED.size() > 0) {
                W.emit("stdout", new String(PRINTED.toByteArray(), StandardCharsets.UTF_8));
                PRINTED.reset();
            }
            result.put("trace", W.trace);
            result.put("pulses", W.describe());
            result.put("course", courseState());
            results.add(result);
        }
        return results;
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
    /** The case's SkullballBehavior, made at its first use. */
    private static content.region.morytania.werewolfagility.SkullballBehavior skullball;
    private static content.region.morytania.werewolfagility.SkullballBehavior skullball() {
        if (skullball == null) skullball = new content.region.morytania.werewolfagility.SkullballBehavior();
        return skullball;
    }
    /** The MapArea a werewolf op names: the defined listener when it is of that class, else a new one. */
    private static core.api.MapArea area(String name) throws Throwable {
        if (name.endsWith("SkullballBehavior")) return skullball();
        if (listener != null && listener.getClass().getName().equals(name)) return (core.api.MapArea) listener;
        return (core.api.MapArea) Class.forName(name).getDeclaredConstructor().newInstance();
    }
    /** An entity of a werewolf op: "p" the player, else the k-th NPC made. */
    private static core.game.node.entity.Entity entity(JSONObject op) {
        Object e = op.get("entity");
        if (e == null || "p".equals(e)) return W.player;
        int k = ((Number) e).intValue();
        return k < W.npcs.size() ? W.npcs.get(k) : null;
    }

    /** The classes whose static Animation objects ForceMovement.run may raise. */
    private static final String[] ANIMATION_OWNERS = {
        "core.game.node.entity.impl.ForceMovement",
        "content.global.skill.agility.shortcuts.FenceJumpShortcut",
        "content.global.skill.agility.shortcuts.StrangeFloorShortcut",
        "content.global.skill.agility.shortcuts.AlKharidPitShortcut",
        "content.global.skill.agility.shortcuts.ZanarisSqueezeShortcut",
        "content.global.skill.agility.shortcuts.TunnelShortcut",
        "content.global.skill.agility.shortcuts.SteppingStoneShortcut",
    };
    private static final java.util.Map<java.lang.reflect.Field, Priority> PRISTINE = new java.util.HashMap<>();
    /** Each case starts with the static animations' priorities as the classes made them. */
    private static void restoreStaticAnimations() throws Throwable {
        for (String name : ANIMATION_OWNERS) {
            for (java.lang.reflect.Field f : Class.forName(name).getDeclaredFields()) {
                if (!java.lang.reflect.Modifier.isStatic(f.getModifiers()) || f.getType() != Animation.class) continue;
                f.setAccessible(true);
                Animation a = (Animation) f.get(null);
                if (a == null) continue;
                Priority p = PRISTINE.putIfAbsent(f, a.getPriority());
                if (p != null) a.setPriority(p);
            }
        }
    }

    private static Object courseState() {
        if (W.extension == null) return null;
        AgilityCourse c = (AgilityCourse) W.extension;
        JSONArray passed = new JSONArray();
        for (boolean b : c.getPassedObstacles()) passed.add(b);
        return W.list(c.getClass().getName(), passed);
    }

    private static String failure(RuntimeException e) {
        if (e instanceof NullPointerException) return "Null";
        if (e instanceof ClassCastException) return "Cast";
        if (e instanceof IndexOutOfBoundsException) return "Index";
        return e.getClass().getName();
    }

    private static int n(JSONObject op, String key) { return ((Number) op.get(key)).intValue(); }
    private static double d(JSONObject op, String key) { return ((Number) op.get(key)).doubleValue(); }
    private static Location at(JSONObject op, String key) { return W.place(op.get(key)); }
    private static String text(JSONObject op, String key) { return (String) op.get(key); }
    private static Direction direction(JSONObject op) {
        Object v = op.get("direction");
        return v == null ? null : Direction.valueOf((String) v);
    }
    /** Animation.create(id), or null. */
    private static Animation anim(JSONObject op) {
        Object v = op.get("anim");
        return v == null ? null : Animation.create(((Number) v).intValue());
    }

    private static boolean barb(JSONObject op) { return Boolean.TRUE.equals(op.get("barb")); }
    private static boolean wild(JSONObject op) { return Boolean.TRUE.equals(op.get("wild")); }
    private static boolean pyr(JSONObject op) { return Boolean.TRUE.equals(op.get("pyramid")); }
    private static boolean brimmed(JSONObject op) { return Boolean.TRUE.equals(op.get("brim")); }
    private static Scenery rotated(JSONObject op) {
        return new Scenery(n(op, "id"), at(op, "loc"), op.containsKey("rot") ? n(op, "rot") : 0);
    }
    /** The node of a barbarian handle: a scenery, or an item or NPC of the declared id. */
    private static core.game.node.Node node(JSONObject op) {
        String kind = (String) op.get("node");
        if ("item".equals(kind)) return new W.Thing(n(op, "id"));
        if ("npc".equals(kind)) return new W.Thing(n(op, "id"));
        return new Scenery(n(op, "id"), at(op, "loc"));
    }

    @SuppressWarnings("unchecked")
    private static Object step(JSONObject op) throws Throwable {
        String kind = (String) op.get("op");
        Player p = W.player;
        switch (kind) {
            case "set":
                W.state.putAll((JSONObject) new JSONParser().parse(((JSONObject) op.get("state")).toJSONString()));
                return null;
            case "configure":
                if (brimmed(op)) return brim.newInstance(null).getClass().getName();
                if (pyr(op)) return pyramid.newInstance(null).getClass().getName();
                if (wild(op)) return wilderness.newInstance(null).getClass().getName();
                return (barb(op) ? barbarian.newInstance(null) : course.newInstance(null)).getClass().getName();
            case "handle":
                if (brimmed(op)) return brim.handle(p, rotated(op), text(op, "option"));
                if (pyr(op)) return pyramid.handle(p, rotated(op), text(op, "option"));
                if (wild(op)) return wilderness.handle(p, new Scenery(n(op, "id"), at(op, "loc")), text(op, "option"));
                return barb(op) ? barbarian.handle(p, node(op), text(op, "option"))
                        : course.handle(p, new Scenery(n(op, "id"), at(op, "loc")), text(op, "option"));
            case "destination":
                if (brimmed(op)) return W.loc(brim.getDestination(p, rotated(op)));
                if (pyr(op)) return W.loc(pyramid.getDestination(p, rotated(op)));
                if (wild(op)) return W.loc(wilderness.getDestination(p, new Scenery(n(op, "id"), at(op, "loc"))));
                return W.loc(barb(op) ? barbarian.getDestination(p, node(op))
                        : course.getDestination(p, new Scenery(n(op, "id"), at(op, "loc"))));
            case "getCourse":
                if (pyr(op)) return pyramid.getCourse(p).getClass().getName();
                if (wild(op)) return wilderness.getCourse(p).getClass().getName();
                return (barb(op) ? barbarian.getCourse(p) : course.getCourse(p)).getClass().getName();
            case "shortcut_configure":
                ((core.plugin.Plugin<?>) Class.forName(text(op, "class")).getDeclaredConstructor().newInstance()).newInstance(null);
                return null;
            case "shortcut_handle":
            case "shortcut_destination": {
                Object handler = W.handlers.get(n(op, "id") + ":option:" + text(op, "option"));
                if (handler == null) return "no handler";
                core.game.interaction.OptionHandler h = (core.game.interaction.OptionHandler) handler;
                Scenery object = new Scenery(n(op, "id"), at(op, "loc"), op.containsKey("rot") ? n(op, "rot") : 0);
                return kind.equals("shortcut_handle") ? h.handle(p, object, text(op, "option")) : W.loc(h.getDestination(p, object));
            }
            case "shortcut_use": {
                Object handler = W.handlers.get(n(op, "id") + ":use:2");
                if (handler == null) return "no handler";
                core.game.node.Node with = "npc".equals(op.get("with")) ? new W.Thing(n(op, "id")) : new Scenery(n(op, "id"), at(op, "loc"));
                return ((core.game.interaction.UseWithHandler) handler).handle(
                        new core.game.interaction.NodeUsageEvent(p, new core.game.node.item.Item(n(op, "item")), with));
            }
            case "listener_define":
                listener = Class.forName(text(op, "class")).getDeclaredConstructor().newInstance();
                ((core.game.interaction.InteractionListener) listener).defineListeners();
                return null;
            case "listener_overrides":
                ((core.game.interaction.InteractionListener) listener).defineDestinationOverrides();
                return null;
            case "listener_on":
            case "listener_dest": {
                String type = op.containsKey("type") ? text(op, "type") : "SCENERY";
                String key = (kind.equals("listener_dest") ? "dest:" : "") + type + ":" + n(op, "id") + ":" + text(op, "option");
                Object handler = W.listeners.get(key);
                if (handler == null) return "none";
                core.game.node.Node object = type.equals("NPC")
                        ? (n(op, "npc") < W.npcs.size() ? W.npcs.get(n(op, "npc")) : null)
                        : new Scenery(n(op, "id"), at(op, "loc"), n(op, "rot"));
                if (kind.equals("listener_on"))
                    return ((kotlin.jvm.functions.Function2<Player, core.game.node.Node, Boolean>) handler).invoke(p, object);
                return W.loc(((kotlin.jvm.functions.Function2<core.game.node.entity.Entity, core.game.node.Node, Location>) handler).invoke(p, object));
            }
            case "area_borders": {
                JSONArray all = new JSONArray();
                for (core.game.world.map.zone.ZoneBorders b : area(text(op, "class")).defineAreaBorders()) all.add(b.describe());
                return all;
            }
            case "area_leave":
                area(text(op, "class")).areaLeave(entity(op), Boolean.TRUE.equals(op.get("logout")));
                return null;
            case "skull_start":
                content.region.morytania.werewolfagility.SkullballCourse.Companion.startBall(p);
                return null;
            case "skull_clear":
                content.region.morytania.werewolfagility.SkullballCourse.Companion.clearBall(p);
                return null;
            case "skull_tick":
                return skullball().tick((core.game.node.entity.npc.NPC) entity(op));
            case "skull_removal":
                skullball().onRemoval((core.game.node.entity.npc.NPC) entity(op));
                return null;
            case "skull_show":
                content.region.morytania.werewolfagility.SkullballBehavior.Companion.showGoal(p, (core.game.node.entity.npc.NPC) entity(op));
                return null;
            case "skull_define":
                skullball().defineListeners();
                return null;
            case "npc_place":
                // The harness moves an NPC it made without recording it.
                if (n(op, "k") >= W.npcs.size()) return "no npc";
                W.npcs.get(n(op, "k")).place(at(op, "loc"));
                return null;
            case "skull_clear_time": {
                java.lang.reflect.Field f = content.region.morytania.werewolfagility.SkullballBehavior.class.getDeclaredField("clearTime");
                f.setAccessible(true);
                f.setInt(skullball(), n(op, "value"));
                return null;
            }
            case "skull_started":
                // The skullball's start time, `ago` milliseconds before now (the corpus picks ages half a second off
                // a whole second, so the few milliseconds a case takes never change the seconds counted).
                W.store(p, "skullball-starttime", System.currentTimeMillis() - ((Number) op.get("ago")).longValue());
                return null;
            case "calc":
                return W.list(content.region.morytania.werewolfagility.SkullballBehavior.Companion.calcTime(p),
                        content.region.morytania.werewolfagility.SkullballBehavior.Companion.calcExp(p));
            case "extension":
                W.extension = Boolean.TRUE.equals(op.get("gnome")) ? new GnomeStrongholdCourse(p)
                        : Boolean.TRUE.equals(op.get("barb")) ? new BarbarianOutpostCourse(p)
                        : wild(op) ? new WildernessCourse(p) : pyr(op) ? new AgilityPyramidCourse(p) : null;
                return null;
            case "flag":
                ((AgilityCourse) W.extension).flag(n(op, "index"));
                return null;
            case "arena_configure":
                return arena.newInstance(null) == arena;
            case "arena_enter":
                return arena.enter(p);
            case "arena_leave":
                return arena.leave(p, Boolean.TRUE.equals(op.get("logout")));
            case "arena_interact":
                return arena.interact(p, op.containsKey("id") ? rotated(op) : new W.Thing(1), null);
            case "arena_move":
                return arena.move(p, at(op, "loc"), at(op, "dest"));
            case "arena_update":
                arena.locationUpdate(p, null);
                return null;
            case "ticket_configure":
                return tickets.newInstance(null) == tickets;
            case "ticket_handle":
                return tickets.handle(p, new core.game.component.Component(6), 0, n(op, "button"), 0, 0);
            case "zone_configure":
                return zone.newInstance(null) == zone;
            case "zone_enter":
                return zone.enter(p);
            case "zone_move":
                return zone.move(p, at(op, "loc"), at(op, "dest"));
            case "add_config":
                AgilityPyramidCourse.addConfig(p, n(op, "id"), n(op, "value"), Boolean.TRUE.equals(op.get("save")));
                return null;
            case "transform_level":
                return W.loc(AgilityPyramidCourse.transformLevel(at(op, "loc")));
            case "block_npc": {
                // MovingBlockNPC's construct and init, as the NPC spawner makes the class's NPCs.
                MovingBlockNPC npc = (MovingBlockNPC) new MovingBlockNPC().construct(n(op, "id"), at(op, "loc"));
                W.npcs.add(npc);
                npc.init();
                return W.label(npc);
            }
            case "npc_tick":
                if (n(op, "k") >= W.npcs.size()) return "no npc";
                W.npcs.get(n(op, "k")).tick();
                return null;
            case "check_block":
                if (n(op, "k") >= W.npcs.size()) return "no npc";
                ((MovingBlockNPC) W.npcs.get(n(op, "k"))).checkBlock(p);
                return null;
            case "hit": {
                Method m = AgilityCourse.class.getDeclaredMethod("getHitAmount", Player.class);
                m.setAccessible(true);
                return m.invoke(null, p);
            }
            case "hasFailed":
                return AgilityHandler.hasFailed(p, n(op, "level"), d(op, "chance"));
            case "failWalk":
                AgilityHandler.failWalk(p, n(op, "delay"), at(op, "start"), at(op, "end"), at(op, "dest"), anim(op), n(op, "speed"),
                        n(op, "hit"), text(op, "message"), direction(op));
                return null;
            case "fail":
                AgilityHandler.fail(p, n(op, "delay"), at(op, "dest"), anim(op), n(op, "hit"), text(op, "message"));
                return null;
            case "forceWalk":
                if (op.containsKey("delay"))
                    AgilityHandler.forceWalk(p, n(op, "index"), at(op, "start"), at(op, "end"), anim(op), n(op, "speed"), d(op, "xp"),
                            text(op, "message"), n(op, "delay"));
                else if (op.containsKey("direction"))
                    AgilityHandler.forceWalk(p, n(op, "index"), at(op, "start"), at(op, "end"), anim(op), n(op, "speed"), d(op, "xp"),
                            text(op, "message"), direction(op));
                else
                    AgilityHandler.forceWalk(p, n(op, "index"), at(op, "start"), at(op, "end"), anim(op), n(op, "speed"), d(op, "xp"),
                            text(op, "message"));
                return null;
            case "climb":
                if (op.containsKey("delay"))
                    AgilityHandler.climb(p, n(op, "index"), anim(op), at(op, "dest"), d(op, "xp"), text(op, "message"), n(op, "delay"));
                else
                    AgilityHandler.climb(p, n(op, "index"), anim(op), at(op, "dest"), d(op, "xp"), text(op, "message"));
                return null;
            case "walk":
                if (op.containsKey("infinite"))
                    AgilityHandler.walk(p, n(op, "index"), at(op, "start"), at(op, "end"), anim(op), d(op, "xp"), text(op, "message"),
                            Boolean.TRUE.equals(op.get("infinite")));
                else
                    AgilityHandler.walk(p, n(op, "index"), at(op, "start"), at(op, "end"), anim(op), d(op, "xp"), text(op, "message"));
                return null;
            case "setObstacleFlag":
                AgilityHandler.setObstacleFlag(p, n(op, "index"));
                return null;
            case "pulse":
                if (n(op, "k") >= W.pulses.size()) return "no pulse";
                return W.pulses.get(n(op, "k")).pulse();
            case "stop":
                if (n(op, "k") >= W.pulses.size()) return "no pulse";
                W.pulses.get(n(op, "k")).stop();
                return null;
            case "script":
                if (n(op, "k") >= W.scripts.size()) return "no script";
                return W.scripts.get(n(op, "k")).invoke(n(op, "stage"));
            case "logout": {
                kotlin.jvm.functions.Function1<Player, kotlin.Unit> listener = p.logoutListeners.get(text(op, "key"));
                if (listener == null) return "none";
                listener.invoke(p);
                return null;
            }
            default:
                throw new IllegalArgumentException(kind);
        }
    }
}
