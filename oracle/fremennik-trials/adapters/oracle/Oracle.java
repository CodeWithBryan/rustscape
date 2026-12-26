package oracle;

import content.region.fremennik.rellekka.quest.thefremenniktrials.Draugen;
import content.region.fremennik.rellekka.quest.thefremenniktrials.HunterTalismanListener;
import content.region.fremennik.rellekka.quest.thefremenniktrials.KoscheiNPC;
import content.region.fremennik.rellekka.quest.thefremenniktrials.KoscheiSession;
import content.region.fremennik.rellekka.quest.thefremenniktrials.LonghallStageZone;
import content.region.fremennik.rellekka.quest.thefremenniktrials.ManniDialogue;
import content.region.fremennik.rellekka.quest.thefremenniktrials.SeerLockInterfaceListener;
import content.region.fremennik.rellekka.quest.thefremenniktrials.SeersHouseListeners;
import content.region.fremennik.rellekka.quest.thefremenniktrials.TFTInteractionListeners;
import core.game.component.Component;
import core.game.dialogue.DialogueAction;
import core.game.dialogue.DialogueFile;
import core.game.interaction.InteractionListener;
import core.game.node.Node;
import core.game.node.entity.Entity;
import core.game.node.entity.combat.CombatStyle;
import core.game.node.entity.npc.NPC;
import core.game.node.entity.player.Player;
import core.game.node.item.Item;
import core.game.node.scenery.Scenery;
import core.game.world.map.Location;
import java.io.BufferedReader;
import java.io.InputStreamReader;
import java.io.PrintStream;
import java.nio.charset.StandardCharsets;
import kotlin.jvm.functions.Function1;
import kotlin.jvm.functions.Function2;
import kotlin.jvm.functions.Function3;
import kotlin.jvm.functions.Function6;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;
import org.json.simple.parser.JSONParser;

/**
 * Drives the unmodified Fremennik Trials classes over the recording world, one JSON case per line.
 *
 * Operations: `define` (a listener class made and its defineListeners: "tft", "seers", "hunter"; "seerlock" its
 * defineInterfaceListeners), `on` (the handler registered for id and option, on a node), `use` (the use-with handler
 * for used on with), `pulse` (a submitted pulse's pulse()), `script` (a queued script's body at a stage), `file`
 * (the open dialogue file's handle(0, button); its stage after), `action` (the kept dialogue action with a button),
 * `ifaceOpen`, `ifaceClose`, `ifaceButton` (SeerLockInterfaceListener's 298 handlers), `zone` (LonghallStageZone:
 * "new" is newInstance(null), "enter" and "leave" of the player or an NPC), `kCreate`, `kStart`, `kClose` (the
 * player's KoscheiSession), `kNew` (KoscheiNPC(id, location, null)), `kInit`, `kTick`, `kStartDeath`, `kImpact`,
 * `kAttackable`, `kSelect`, `kConstruct`, `kIds`, `kType` (a KoscheiNPC's members), `dNew`, `dInit`, `dTick`,
 * `dDeath` (Draugen(player)'s), `drinking` (ManniDialogue.DrinkingPulse(player, npc, lowAlcohol) made; its index in
 * the pulse list), `move` (the player's location), `lifepoints`.
 * A node is {"scenery": [id, x, y, z]}, {"npc": index}, {"item": [id, amount]} or {"player": true}.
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

    private static Player player;
    private static LonghallStageZone zone;

    @SuppressWarnings("unchecked")
    private static JSONArray run(JSONObject c) throws Throwable {
        W.reset((JSONObject) c.get("state"));
        W.trace = new JSONArray();
        player = new Player();
        zone = null;
        JSONArray npcs = (JSONArray) W.state.get("npcs");
        if (npcs != null) for (Object o : npcs) {
            JSONArray a = (JSONArray) o;
            new NPC(W.n(a, 0), new Location(W.n(a, 1), W.n(a, 2), W.n(a, 3)), true);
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
        return results;
    }

    private static String failure(RuntimeException e) {
        if (e instanceof NullPointerException) return "Null";
        if (e instanceof ClassCastException) return "ClassCast";
        if (e instanceof IndexOutOfBoundsException) return "Index";
        if (e instanceof NumberFormatException) return "NumberFormat";
        return e.getClass().getName() + ": " + e.getMessage();
    }

    private static int i(JSONObject op, String key) { return ((Number) op.get(key)).intValue(); }
    private static Location at(Object o) {
        JSONArray a = (JSONArray) o;
        return new Location(W.n(a, 0), W.n(a, 1), W.n(a, 2));
    }
    private static Node node(Object o) {
        if (o == null) return null;
        JSONObject d = (JSONObject) o;
        if (d.containsKey("scenery")) {
            JSONArray a = (JSONArray) d.get("scenery");
            return new Scenery(W.n(a, 0), new Location(W.n(a, 1), W.n(a, 2), W.n(a, 3)));
        }
        if (d.containsKey("npc")) return W.npcs.get(((Number) d.get("npc")).intValue());
        if (d.containsKey("item")) {
            JSONArray a = (JSONArray) d.get("item");
            return new Item(W.n(a, 0), W.n(a, 1));
        }
        if (d.containsKey("player")) return player;
        throw new IllegalStateException("unknown node " + d);
    }
    private static Entity entity(Object o) { return (Entity) node(o); }
    private static KoscheiNPC koschei(JSONObject op) { return (KoscheiNPC) W.npcs.get(i(op, "npc")); }
    private static Draugen draugen(JSONObject op) { return (Draugen) W.npcs.get(i(op, "npc")); }

    @SuppressWarnings("unchecked")
    private static Object step(JSONObject op) throws Throwable {
        switch ((String) op.get("op")) {
            case "define": {
                String which = (String) op.get("class");
                if ("seerlock".equals(which)) {
                    new SeerLockInterfaceListener().defineInterfaceListeners();
                    return null;
                }
                InteractionListener l = "seers".equals(which) ? new SeersHouseListeners()
                    : "hunter".equals(which) ? new HunterTalismanListener() : new TFTInteractionListeners();
                l.defineListeners();
                return null;
            }
            case "on": {
                Function2<Player, Node, Boolean> h = (Function2<Player, Node, Boolean>) W.handlers.get("on:" + i(op, "id") + ":" + op.get("option"));
                if (h == null) return "none";
                return h.invoke(player, node(op.get("node")));
            }
            case "use": {
                Function3<Player, Node, Node, Boolean> h = (Function3<Player, Node, Node, Boolean>) W.handlers.get("use:" + i(op, "used") + ":" + i(op, "with"));
                if (h == null) return "none";
                return h.invoke(player, node(op.get("usedNode")), node(op.get("node")));
            }
            case "pulse": {
                int k = i(op, "index");
                if (k >= W.pulses.size()) return "none";
                return W.pulses.get(k).pulse();
            }
            case "script": {
                int k = i(op, "index");
                if (k >= W.scripts.size()) return "none";
                return W.scripts.get(k).invoke(i(op, "stage"));
            }
            case "file": {
                DialogueFile f = (DialogueFile) W.file;
                if (f == null) return "none";
                f.handle(0, i(op, "button"));
                return f.getStage();
            }
            case "action": {
                DialogueAction a = (DialogueAction) W.action;
                if (a == null) return "none";
                W.action = null;
                a.handle(player, i(op, "button"));
                return null;
            }
            case "ifaceOpen": {
                Function2<Player, Component, Boolean> h = (Function2<Player, Component, Boolean>) W.iface.get("open:298");
                if (h == null) return "none";
                return h.invoke(player, new Component(298));
            }
            case "ifaceClose": {
                Function2<Player, Component, Boolean> h = (Function2<Player, Component, Boolean>) W.iface.get("close:298");
                if (h == null) return "none";
                return h.invoke(player, new Component(298));
            }
            case "ifaceButton": {
                Function6<Player, Component, Integer, Integer, Integer, Integer, Boolean> h =
                    (Function6<Player, Component, Integer, Integer, Integer, Integer, Boolean>) W.iface.get("button:298");
                if (h == null) return "none";
                return h.invoke(player, new Component(298), 155, i(op, "button"), -1, -1);
            }
            case "zone": {
                String call = (String) op.get("call");
                if ("new".equals(call)) {
                    zone = new LonghallStageZone().newInstance(null);
                    return null;
                }
                if (zone == null) return "none";
                Entity e = op.get("who") == null ? null : entity(op.get("who"));
                return "enter".equals(call) ? zone.enter(e) : zone.leave(e, Boolean.TRUE.equals(op.get("logout")));
            }
            case "kCreate":
                KoscheiSession.Companion.create(player);
                return null;
            case "kStart":
                KoscheiSession.Companion.getSession(player).start();
                return null;
            case "kClose":
                KoscheiSession.Companion.getSession(player).close();
                return null;
            case "kNew":
                return W.name(new KoscheiNPC(i(op, "id"), at(op.get("at")), null));
            case "kInit":
                koschei(op).init();
                return null;
            case "kTick":
                koschei(op).handleTickActions();
                return null;
            case "kStartDeath":
                koschei(op).startDeath(entity(op.get("killer")));
                return null;
            case "kImpact":
                koschei(op).sendImpact(new core.game.node.entity.combat.BattleState());
                return null;
            case "kAttackable":
                return koschei(op).isAttackable(entity(op.get("entity")), CombatStyle.MELEE, false);
            case "kSelect":
                return koschei(op).canSelectTarget(entity(op.get("target")));
            case "kConstruct":
                return W.name(koschei(op).construct(i(op, "id"), at(op.get("at"))));
            case "kIds": {
                JSONArray a = new JSONArray();
                for (int id : koschei(op).getIds()) a.add(id);
                return a;
            }
            case "kType": {
                KoscheiNPC.KoscheiType t = koschei(op).getType();
                return t == null ? null : t.name();
            }
            case "dNew":
                return W.name(new Draugen(player));
            case "dInit":
                draugen(op).init();
                return null;
            case "dTick":
                draugen(op).handleTickActions();
                return null;
            case "dDeath":
                draugen(op).finalizeDeath(entity(op.get("killer")));
                return null;
            case "drinking": {
                NPC npc = op.get("npc") == null ? null : W.npcs.get(i(op, "npc"));
                Object low = op.get("low");
                W.pulses.add(low == null ? new ManniDialogue.DrinkingPulse(player, npc, null)
                    : new ManniDialogue.DrinkingPulse(player, npc, (Boolean) low));
                return W.pulses.size() - 1;
            }
            case "move":
                W.location = at(op.get("at"));
                return null;
            case "lifepoints":
                W.lifepoints = i(op, "value");
                return null;
            default:
                throw new IllegalStateException("unknown op " + op.get("op"));
        }
    }
}
