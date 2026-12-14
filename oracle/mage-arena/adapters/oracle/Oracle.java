package oracle;

import content.data.GodType;
import content.minigame.magearena.KolodionNPC;
import content.minigame.magearena.KolodionSession;
import content.minigame.magearena.MageArenaNPC;
import content.minigame.magearena.MageArenaPlugin;
import core.game.dialogue.DialoguePlugin;
import core.game.node.Node;
import core.game.node.entity.Entity;
import core.game.node.entity.combat.BattleState;
import core.game.node.entity.combat.CombatStyle;
import core.game.node.entity.npc.AbstractNPC;
import core.game.node.entity.npc.NPC;
import core.game.node.entity.player.Player;
import core.game.node.item.GroundItem;
import core.game.node.item.Item;
import core.game.node.scenery.Scenery;
import core.game.world.map.Location;
import java.io.BufferedReader;
import java.io.InputStreamReader;
import java.io.PrintStream;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.List;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;
import org.json.simple.parser.JSONParser;

/**
 * Drives the unmodified Mage Arena classes over the recording world, one JSON case per line.
 *
 * Operations: `boot` (MageArenaPlugin.newInstance: its ClassScanner definitions and handler registrations),
 * `handle` (MageArenaPlugin.handle of a scenery, ground item or inventory item), `walk` (isWalk(player, node) and
 * isWalk()), `destination` (getDestination(player, scenery)), `action` (the player's first kept DialogueAction's
 * handle), `pulse` (a submitted pulse's pulse()), `leave` and `attack` (MageArenaZone's leave and continueAttack),
 * `create`, `start`, `close` and `session` (KolodionSession's create, start, close and getSession, which answers the session's Kolodion), `kolodion` and
 * `mage` (a KolodionNPC without a session and a MageArenaNPC constructed), `npc` (an NPC's attacking and inCombat
 * flags), `plain` (a plain NPC), `init`, `tick`, `death`, `impact`, `attackable`, `select` (the NPC classes' hooks;
 * impact is KolodionNPC's swing handler's), `open` and `dialogue` (a registered dialogue's newInstance and open, and
 * the open one's handle), and `capes` (GodType.getCape and hasAny).
 */
public final class Oracle {
    private static MageArenaPlugin plugin;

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

    @SuppressWarnings("unchecked")
    private static JSONArray run(JSONObject c) throws Throwable {
        JSONObject s = (JSONObject) c.get("state");
        W.reset(s);
        plugin = null;
        List<Player> players = new ArrayList<>();
        for (Object p : (JSONArray) s.get("players")) players.add(new Player((JSONObject) p));
        List<KolodionSession> sessions = new ArrayList<>();
        JSONArray results = new JSONArray();
        for (Object o : (JSONArray) c.get("ops")) {
            JSONObject op = (JSONObject) o;
            W.trace = new JSONArray();
            JSONObject result = new JSONObject();
            try {
                result.put("result", step(op, players, sessions));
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
    private static NPC npc(Object serial) { return W.npcList.get(((Number) serial).intValue()); }
    /** An entity reference: {"player": i} or {"npc": serial}. */
    private static Entity entity(Object o, List<Player> players) {
        JSONObject e = (JSONObject) o;
        return e.get("player") != null ? players.get(((Number) e.get("player")).intValue()) : npc(e.get("npc"));
    }
    private static Node node(JSONObject n) {
        String kind = (String) n.get("kind");
        int id = i(n, "id");
        Location at = n.get("at") == null ? new Location(0, 0, 0) : loc(n.get("at"));
        if (kind.equals("scenery")) return new Scenery(id, at);
        if (kind.equals("ground")) return new GroundItem(id, at);
        return new Item(id);
    }
    private static String name(Entity e) { return e == null ? null : e.name; }

    private static Object step(JSONObject op, List<Player> players, List<KolodionSession> sessions) throws Throwable {
        String kind = (String) op.get("op");
        switch (kind) {
            case "boot":
                plugin = new MageArenaPlugin();
                plugin.newInstance(null);
                return null;
            case "handle":
                return plugin.handle(who(op, players), node((JSONObject) op.get("node")), (String) op.get("option"));
            case "walk": {
                JSONArray a = new JSONArray();
                a.add(plugin.isWalk(who(op, players), node((JSONObject) op.get("node"))));
                a.add(plugin.isWalk());
                return a;
            }
            case "destination": {
                Location l = plugin.getDestination(who(op, players), new Scenery(i(op, "id"), loc(op.get("at"))));
                return l == null ? null : W.loc(l);
            }
            case "action": {
                Player p = who(op, players);
                p.getDialogueInterpreter().actions.remove(0).handle(p, i(op, "button"));
                return null;
            }
            case "pulse":
                return W.pulses.get(i(op, "index")).pulse();
            case "leave":
                return MageArenaPlugin.MAGE_ARENA.leave(who(op, players), (Boolean) op.get("logout"));
            case "attack":
                return MageArenaPlugin.MAGE_ARENA.continueAttack(entity(op.get("attacker"), players), entity(op.get("target"), players),
                    CombatStyle.valueOf((String) op.get("style")), true);
            case "create": {
                KolodionSession session = KolodionSession.create(who(op, players));
                sessions.add(session);
                return name(session.getKolodion());
            }
            case "start":
                sessions.get(i(op, "session")).start();
                return null;
            case "close":
                sessions.get(i(op, "session")).close();
                return null;
            case "session": {
                KolodionSession session = KolodionSession.getSession(who(op, players));
                return session == null ? null : name(session.getKolodion());
            }
            case "kolodion":
                return name(new KolodionNPC(i(op, "id"), loc(op.get("at")), null));
            case "mage":
                return name(new MageArenaNPC(i(op, "id"), loc(op.get("at"))));
            case "plain":
                return name(new NPC(i(op, "id"), loc(op.get("at"))));
            case "npc": {
                NPC n = npc(op.get("npc"));
                W.setFlag(n.name, "attacking", Boolean.TRUE.equals(op.get("attacking")));
                W.setFlag(n.name, "inCombat", Boolean.TRUE.equals(op.get("inCombat")));
                return null;
            }
            case "init":
                npc(op.get("npc")).init();
                return null;
            case "tick":
                npc(op.get("npc")).handleTickActions();
                return null;
            case "death":
                npc(op.get("npc")).startDeath(entity(op.get("killer"), players));
                return null;
            case "impact": {
                AbstractNPC n = (AbstractNPC) npc(op.get("npc"));
                n.getSwingHandler(true).impact(n, entity(op.get("victim"), players), new BattleState());
                return null;
            }
            case "attackable":
                return ((AbstractNPC) npc(op.get("npc"))).isAttackable(entity(op.get("entity"), players), CombatStyle.valueOf((String) op.get("style")), true);
            case "select":
                return ((AbstractNPC) npc(op.get("npc"))).canSelectTarget(entity(op.get("target"), players));
            case "open": {
                Player p = who(op, players);
                DialoguePlugin d = W.dialogues.get(i(op, "key")).newInstance(p);
                p.getDialogueInterpreter().current = d;
                Object[] args = op.get("npc") == null ? new Object[0] : new Object[] { npc(op.get("npc")) };
                return d.open(args);
            }
            case "dialogue":
                return who(op, players).getDialogueInterpreter().current.handle(0, i(op, "button"));
            case "capes": {
                Player p = who(op, players);
                GodType g = GodType.getCape(p);
                JSONArray a = new JSONArray();
                a.add(g == null ? null : g.name());
                a.add(GodType.hasAny(p));
                return a;
            }
            default:
                throw new IllegalArgumentException(kind);
        }
    }
}
