package oracle;

import content.global.skill.summoning.familiar.BeaverDialogue;
import content.global.skill.summoning.familiar.DismissDialoguePlugin;
import content.global.skill.summoning.familiar.Familiar;
import content.global.skill.summoning.familiar.FamiliarDialoguePlugin;
import content.global.skill.summoning.familiar.LavaTitanDialogue;
import content.global.skill.summoning.familiar.LavaTitanOptionPlugin;
import content.global.skill.summoning.familiar.MacawNPC;
import content.global.skill.summoning.familiar.RemoteViewDialogue;
import content.global.skill.summoning.familiar.SpiritGraahkDialogue;
import content.global.skill.summoning.familiar.SpiritGraahkOptionPlugin;
import content.global.skill.summoning.familiar.SpiritKyattDialogue;
import content.global.skill.summoning.familiar.SpiritKyattOptionPlugin;
import content.global.skill.summoning.pet.KittenInteractDialogue;
import content.global.skill.summoning.pet.Pet;
import core.game.dialogue.DialogueInterpreter;
import core.game.dialogue.DialoguePlugin;
import core.game.interaction.OptionHandler;
import core.game.node.Node;
import core.game.node.entity.npc.NPC;
import core.game.node.entity.player.Player;
import core.game.node.scenery.Scenery;
import java.io.BufferedReader;
import java.io.InputStreamReader;
import java.io.PrintStream;
import java.nio.charset.StandardCharsets;
import java.util.LinkedHashMap;
import java.util.Map;
import java.util.TreeMap;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;
import org.json.simple.parser.JSONParser;

/** Drives the familiar dialogues and option plugins over the recording world, one JSON case per line. */
public final class Oracle {
    private static final Map<String, Node> nodes = new LinkedHashMap<>();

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

    private static int num(Object o) { return ((Number) o).intValue(); }

    private static DialoguePlugin plugin(String name, Player player) {
        switch (name) {
            case "familiar": return new FamiliarDialoguePlugin(player);
            case "dismiss": return new DismissDialoguePlugin(player);
            case "lava": return new LavaTitanDialogue(player);
            case "kyatt": return new SpiritKyattDialogue(player);
            case "graahk": return new SpiritGraahkDialogue(player);
            case "beaver": return new BeaverDialogue(player);
            case "kitten": return new KittenInteractDialogue(player);
            case "macaw": return new MacawNPC().new MacawDialogue(player);
            case "remoteView": return new RemoteViewDialogue(player);
            default: throw new IllegalArgumentException(name);
        }
    }

    private static OptionHandler handler(String name) {
        switch (name) {
            case "lavaOption": return new LavaTitanOptionPlugin();
            case "graahkOption": return new SpiritGraahkOptionPlugin();
            case "kyattOption": return new SpiritKyattOptionPlugin();
            default: throw new IllegalArgumentException(name);
        }
    }

    @SuppressWarnings("unchecked")
    private static JSONArray run(JSONObject c) throws Throwable {
        JSONObject state = (JSONObject) c.get("state");
        nodes.clear();
        W.draws = new JSONArray();
        W.draws.addAll((JSONArray) state.get("draws"));
        W.local.clear();
        W.pulses.clear();
        W.ticks = state.get("ticks") == null ? 0 : num(state.get("ticks"));
        JSONObject declared = (JSONObject) state.get("nodes");
        for (Object k : new TreeMap<>(declared).keySet()) {
            JSONObject n = (JSONObject) declared.get(k);
            String key = (String) k;
            String kind = (String) n.get("kind");
            int id = n.get("id") == null ? -1 : num(n.get("id"));
            Node node;
            switch (kind) {
                case "player": node = new Player(key); break;
                case "familiar": node = new Familiar(key, id); break;
                case "pet": {
                    Pet pet = new Pet(key, id);
                    pet.itemId = num(n.get("itemId"));
                    node = pet;
                    break;
                }
                case "npc": node = new NPC(key, id); break;
                case "macaw": {
                    MacawNPC macaw = new MacawNPC(null, id);
                    macaw.key = key;
                    node = macaw;
                    break;
                }
                case "scenery": node = new Scenery(key, id); break;
                default: throw new IllegalArgumentException(kind);
            }
            nodes.put(key, node);
        }
        for (Object k : declared.keySet()) {
            JSONObject n = (JSONObject) declared.get(k);
            Node node = nodes.get((String) k);
            if (node instanceof Player) {
                Player p = (Player) node;
                if (n.get("summoning") != null) p.getSkills().summoning = num(n.get("summoning"));
                if (n.get("room") != null) p.getInventory().room = (Boolean) n.get("room");
                if (n.get("teleport") != null) p.teleportAllowed = (Boolean) n.get("teleport");
                if (n.get("familiar") != null) p.getFamiliarManager().familiar = (Familiar) nodes.get((String) n.get("familiar"));
            }
            if (node instanceof NPC && n.get("name") != null) ((NPC) node).name = (String) n.get("name");
            if (node instanceof core.game.node.entity.Entity && n.get("at") != null) {
                JSONArray at = (JSONArray) n.get("at");
                ((core.game.node.entity.Entity) node).location = new core.game.world.map.Location(num(at.get(0)), num(at.get(1)), num(at.get(2)));
            }
            if (node instanceof Player && n.get("local") != null) {
                for (Object l : (JSONArray) n.get("local")) W.local.add((NPC) nodes.get((String) l));
            }
            if (node instanceof Familiar && n.get("active") != null) ((Familiar) node).active = (Boolean) n.get("active");
            if (node instanceof Familiar && n.get("owner") != null) ((Familiar) node).owner = (Player) nodes.get((String) n.get("owner"));
        }
        Player player = (Player) nodes.get("p");
        DialoguePlugin current = null;
        JSONArray results = new JSONArray();
        for (Object o : (JSONArray) c.get("ops")) {
            JSONObject op = (JSONObject) o;
            W.trace = new JSONArray();
            JSONObject result = new JSONObject();
            try {
                String kind = (String) op.get("op");
                Object value = null;
                switch (kind) {
                    case "new":
                        current = plugin((String) op.get("class"), player);
                        break;
                    case "open": {
                        JSONArray keys = (JSONArray) op.get("args");
                        Object[] args = new Object[keys.size()];
                        for (int i = 0; i < args.length; i++) args[i] = nodes.get((String) keys.get(i));
                        value = current.open(args);
                        break;
                    }
                    case "handle":
                        value = current.handle(num(op.get("iface")), num(op.get("button")));
                        break;
                    case "ids": {
                        JSONArray ids = new JSONArray();
                        for (int id : plugin((String) op.get("class"), null).getIds()) ids.add(id);
                        value = ids;
                        break;
                    }
                    case "register":
                        if ("macawNpc".equals(op.get("class"))) new MacawNPC().newInstance(null);
                        else handler((String) op.get("class")).newInstance(null);
                        break;
                    case "option":
                        value = handler((String) op.get("class")).handle(player, nodes.get((String) op.get("node")), (String) op.get("option"));
                        break;
                    case "pulse":
                        value = W.pulses.remove(0).pulse();
                        break;
                    case "key":
                        value = DialogueInterpreter.getDialogueKey((String) op.get("name"));
                        break;
                    default:
                        throw new IllegalArgumentException(kind);
                }
                result.put("result", value);
            } catch (RuntimeException e) {
                result.put("throws", e instanceof NullPointerException ? "Null"
                        : e instanceof ClassCastException ? "Cast"
                        : e instanceof ArrayIndexOutOfBoundsException ? "Index" : e.getClass().getName());
            }
            result.put("trace", W.trace);
            if (current != null) {
                result.put("stage", current.oracleStage());
                result.put("npc", current.oracleNpc() == null ? null : "@" + current.oracleNpc().key);
            }
            results.add(result);
        }
        return results;
    }
}
