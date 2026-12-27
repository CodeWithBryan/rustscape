package oracle;

import content.region.misthalin.dorgeshuun.quest.thelosttribe.*;
import core.game.interaction.NodeUsageEvent;
import core.game.node.Node;
import core.game.node.entity.player.Player;
import core.game.node.entity.player.link.emote.Emotes;
import core.game.node.item.Item;
import core.game.node.scenery.Scenery;
import core.game.world.map.Direction;
import core.game.world.map.Location;
import java.io.BufferedReader;
import java.io.InputStreamReader;
import java.io.PrintStream;
import java.nio.charset.StandardCharsets;
import kotlin.jvm.functions.Function0;
import kotlin.jvm.functions.Function2;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;
import org.json.simple.parser.JSONParser;

/**
 * Drives the unmodified Lost Tribe classes over the recording world, one JSON case per line.
 *
 * Operations: `register` (each class's registration: the option handlers' and PickaxeOnRubble's newInstance,
 * PickpocketSigmund's defineListeners, HistoryOfTheGoblinRace's newInstance, CaveZone's newInstance), `option`
 * (`handler` "tribe", "chest" or "rock": its handle(player, node, option)), `dest` (CaveRockHandler.getDestination),
 * `use` (PickaxeOnRubble.handle with the used item on a node), `pickpocket` (the registered lambda on an NPC),
 * `tick` (the first submitted pulse's pulse(); removed once done), `bookOpen` / `bookClose` / `bookButton`
 * (HistoryOfTheGoblinRace's open, the close event it set, handle), `move` (CaveZone.move from a tile), `follow`
 * (GoblinFollower.sendToMines or sendToLumbridge), `cutscene` (LostTribeCutscene(player).setup()), `runStage`,
 * `end` (the kept end action) and `emote` (Emotes.valueOf(e).play(player)). A node is {"item": id},
 * {"scenery": [id, x, y, z, direction]} or {"npc": index}.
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
    private static LostTribeCutscene cutscene;

    static int n(Object o) { return ((Number) o).intValue(); }

    static Node node(JSONObject a) {
        if (a.get("item") != null) return new Item(n(a.get("item")));
        if (a.get("npc") != null) return W.npcs.get(n(a.get("npc")));
        JSONArray s = (JSONArray) a.get("scenery");
        return new Scenery(n(s.get(0)), new Location(n(s.get(1)), n(s.get(2)), n(s.get(3))), Direction.valueOf((String) s.get(4)));
    }
    static Location at(Object o) { JSONArray a = (JSONArray) o; return new Location(n(a.get(0)), n(a.get(1)), n(a.get(2))); }

    @SuppressWarnings("unchecked")
    private static JSONArray run(JSONObject c) throws Throwable {
        W.reset((JSONObject) c.get("state"));
        W.trace = new JSONArray();
        player = new Player();
        cutscene = null;
        JSONArray expected = new JSONArray();
        for (Object o : (JSONArray) c.get("actions")) {
            JSONObject a = (JSONObject) o;
            W.trace = new JSONArray();
            JSONObject step = new JSONObject();
            Object result = null;
            String error = null;
            try {
                result = act(a);
            } catch (Throwable e) {
                error = e.getClass().getSimpleName();
            }
            step.put("events", W.trace);
            step.put("result", result);
            step.put("error", error);
            expected.add(step);
        }
        return expected;
    }

    @SuppressWarnings("unchecked")
    private static Object act(JSONObject a) throws Throwable {
        String op = (String) a.get("op");
        switch (op) {
            case "register":
                new LostTribeOptionHandler().newInstance(null);
                new PickaxeOnRubble().newInstance(null);
                new SigmundChestHandler().newInstance(null);
                new CaveRockHandler().newInstance(null);
                new HistoryOfTheGoblinRace().newInstance(null);
                new PickpocketSigmund().defineListeners();
                new CaveZone().newInstance(kotlin.Unit.INSTANCE);
                return null;
            case "option": {
                String h = (String) a.get("handler");
                core.game.interaction.OptionHandler handler = h.equals("tribe") ? new LostTribeOptionHandler()
                    : h.equals("chest") ? new SigmundChestHandler() : new CaveRockHandler();
                return handler.handle(player, node(a), (String) a.get("option"));
            }
            case "dest":
                return W.loc(new CaveRockHandler().getDestination(player, node(a)));
            case "use":
                return new PickaxeOnRubble().handle(new NodeUsageEvent(player, new Item(n(a.get("item"))), node(a)));
            case "pickpocket": {
                Function2<Player, Node, Boolean> f = (Function2<Player, Node, Boolean>) W.handlers.get("on:2082:pickpocket");
                return f.invoke(player, node(a));
            }
            case "tick": {
                if (W.pulses.isEmpty()) return "none";
                core.game.system.task.Pulse p = W.pulses.get(0);
                boolean done = p.pulse();
                if (done) W.pulses.remove(0);
                return W.list(done, p.getDelay());
            }
            case "bookOpen":
            {
                core.game.component.Component comp = new core.game.component.Component(183);
                new HistoryOfTheGoblinRace().open(player, comp);
                W.component = comp;
                return null;
            }
            case "bookClose": {
                core.game.component.Component comp = W.component;
                return comp.closeEvent.close(player, comp);
            }
            case "bookButton":
                return new HistoryOfTheGoblinRace().handle(player, new core.game.component.Component(183), 0, n(a.get("b")), 0, 0);
            case "move":
                return W.zone.move(player, at(a.get("from")), at(a.get("to")));
            case "follow":
                if ("mines".equals(a.get("to"))) GoblinFollower.INSTANCE.sendToMines(player);
                else GoblinFollower.INSTANCE.sendToLumbridge(player);
                return null;
            case "cutscene":
                cutscene = new LostTribeCutscene(player);
                cutscene.setup();
                return null;
            case "runStage":
                cutscene.runStage(n(a.get("s")));
                return null;
            case "end":
                ((Function0<?>) W.kept.get("end")).invoke();
                return null;
            case "emote":
                Emotes.valueOf((String) a.get("e")).play(player);
                return null;
            default:
                throw new IllegalArgumentException(op);
        }
    }
}
