package oracle;

import content.region.kandarin.ardougne.quest.plaguecity.PlagueCityListeners;
import content.region.kandarin.ardougne.quest.plaguecity.UndergroundCutscene;
import content.region.kandarin.ardougne.quest.plaguecity.dialogue.mourners.MournerKidnapDialogue;
import content.region.kandarin.ardougne.westardougne.handlers.MournerHQDoors;
import content.region.kandarin.ardougne.westardougne.handlers.SarahsBox;
import core.game.dialogue.DialogueFile;
import core.game.interaction.InteractionListener;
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
import kotlin.jvm.functions.Function0;
import kotlin.jvm.functions.Function1;
import kotlin.jvm.functions.Function2;
import kotlin.jvm.functions.Function3;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;
import org.json.simple.parser.JSONParser;

/**
 * Drives the unmodified Plague City classes over the recording world, one JSON case per line.
 *
 * Operations: `define` (a listener class's defineListeners then defineDestinationOverrides: "listeners", "sarah",
 * "hq"), `on` (the handler registered for id and option, on a node), `use` (the use-with handler for used on with),
 * `dig` (the dig handler at a location), `dest` (a destination override), `script` (a queued script's body at a
 * stage), `file` (the open dialogue file's handle(0, button); its stage after), `setStage` (the file's stage, as the
 * interpreter's topic choice sets it), `kidnap` (MournerKidnapDialogue's handle(0, 0) with an NPC, as
 * DialoguePlugin.open does), `ids` (its getIds), `cutscene` (UndergroundCutscene(player).setup()), `runStage`,
 * `continue` and `endActions` (the kept cutscene lambdas), `move` (the player's location).
 * A node is {"scenery": [id, x, y, z]}, {"npc": index} or {"item": [id, amount]}.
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
    private static UndergroundCutscene cutscene;

    @SuppressWarnings("unchecked")
    private static JSONArray run(JSONObject c) throws Throwable {
        W.reset((JSONObject) c.get("state"));
        W.trace = new JSONArray();
        player = new Player();
        cutscene = null;
        // The companion's shared fields, fresh for each case (the original shares them between all dialogues).
        content.region.kandarin.ardougne.quest.plaguecity.dialogue.mourners.MournerKidnapDialogueFile.Companion.setCloseMourner(null);
        content.region.kandarin.ardougne.quest.plaguecity.dialogue.mourners.MournerKidnapDialogueFile.Companion.setFarMourner(null);
        content.region.kandarin.ardougne.quest.plaguecity.dialogue.mourners.MournerKidnapDialogueFile.Companion.setEast(false);
        JSONArray npcs = (JSONArray) W.state.get("npcs");
        if (npcs != null) for (Object o : npcs) {
            JSONArray a = (JSONArray) o;
            new NPC(n(a, 0), new Location(n(a, 1), n(a, 2), n(a, 3)), true);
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

    private static int n(JSONArray a, int k) { return ((Number) a.get(k)).intValue(); }

    private static String failure(RuntimeException e) {
        if (e instanceof NullPointerException) return "Null";
        if (e instanceof ClassCastException) return "ClassCast";
        if (e instanceof kotlin.UninitializedPropertyAccessException) return "Uninitialized";
        return e.getClass().getName() + ": " + e.getMessage();
    }

    private static int i(JSONObject op, String key) { return ((Number) op.get(key)).intValue(); }
    private static Location at(Object o) {
        JSONArray a = (JSONArray) o;
        return new Location(n(a, 0), n(a, 1), n(a, 2));
    }
    private static Node node(Object o) {
        JSONObject d = (JSONObject) o;
        if (d.containsKey("scenery")) {
            JSONArray a = (JSONArray) d.get("scenery");
            return new Scenery(n(a, 0), new Location(n(a, 1), n(a, 2), n(a, 3)));
        }
        if (d.containsKey("npc")) return W.npcs.get(((Number) d.get("npc")).intValue());
        if (d.containsKey("item")) {
            JSONArray a = (JSONArray) d.get("item");
            return new Item(n(a, 0), n(a, 1));
        }
        if (d.containsKey("player")) return player;
        throw new IllegalStateException("unknown node " + d);
    }

    @SuppressWarnings("unchecked")
    private static Object step(JSONObject op) throws Throwable {
        switch ((String) op.get("op")) {
            case "define": {
                String which = (String) op.get("class");
                InteractionListener l = "sarah".equals(which) ? new SarahsBox()
                    : "hq".equals(which) ? new MournerHQDoors() : new PlagueCityListeners();
                l.defineListeners();
                l.defineDestinationOverrides();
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
            case "dig": {
                Location l = at(op.get("at"));
                Function1<Player, ?> h = (Function1<Player, ?>) W.handlers.get("dig:" + l.getX() + "," + l.getY() + "," + l.getZ());
                if (h == null) return "none";
                h.invoke(player);
                return null;
            }
            case "dest": {
                Function2<Object, Node, Location> h = (Function2<Object, Node, Location>) W.handlers.get("dest:" + i(op, "id") + ":" + op.get("option"));
                if (h == null) return "none";
                return W.loc(h.invoke(player, node(op.get("node"))));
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
            case "setStage": {
                DialogueFile f = (DialogueFile) W.file;
                if (f == null) return "none";
                f.setStage(i(op, "stage"));
                return null;
            }
            case "kidnap": {
                MournerKidnapDialogue d = new MournerKidnapDialogue(player);
                d.npc = op.get("npc") == null ? null : W.npcs.get(i(op, "npc"));
                return d.handle(0, 0);
            }
            case "ids": {
                JSONArray a = new JSONArray();
                for (int id : new MournerKidnapDialogue(player).getIds()) a.add(id);
                return a;
            }
            case "cutscene":
                cutscene = new UndergroundCutscene(player);
                cutscene.setup();
                return null;
            case "runStage":
                if (cutscene == null) return "none";
                cutscene.runStage(i(op, "stage"));
                return null;
            case "continue": {
                Function0<?> f = (Function0<?>) W.kept.remove("continue");
                if (f == null) return "none";
                f.invoke();
                return null;
            }
            case "endActions": {
                Function0<?> f = (Function0<?>) W.kept.remove("end");
                if (f == null) return "none";
                f.invoke();
                return null;
            }
            case "move":
                player.setLocation(at(op.get("at")));
                return null;
            default:
                throw new IllegalStateException("unknown op " + op.get("op"));
        }
    }
}
