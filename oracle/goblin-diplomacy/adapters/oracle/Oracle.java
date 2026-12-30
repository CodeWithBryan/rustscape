package oracle;

import content.region.asgarnia.goblinvillage.quest.goblindiplomacy.GDiplomacyCutscene;
import content.region.asgarnia.goblinvillage.quest.goblindiplomacy.GoblinDiplomacyPlugin;
import content.region.asgarnia.goblinvillage.quest.goblindiplomacy.GrubFoot;
import core.game.activity.CutscenePlugin;
import core.game.interaction.NodeUsageEvent;
import core.game.node.Node;
import core.game.node.entity.npc.NPC;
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

/** Drives the unmodified Goblin Diplomacy cutscene, its GoblinGeneralDialogue, GoblinDiplomacyPlugin with its
 * GoblinMailPlugin and GrubFoot over the recording world, one JSON case per line. */
public final class Oracle {
    private static CutscenePlugin proto;
    private static GoblinDiplomacyPlugin plugin;
    private static GoblinDiplomacyPlugin.GoblinMailPlugin mail;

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
        W.state = (JSONObject) new JSONParser().parse(((JSONObject) c.get("state")).toJSONString());
        W.player = new core.game.node.entity.player.Player();
        W.pulses.clear();
        W.cutscene = null;
        W.dialogue = null;
        proto = null;
        plugin = null;
        mail = null;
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
            result.put("stage", W.dialogue == null ? null : W.dialogue.oracleStage());
            result.put("view", view());
            results.add(result);
        }
        return results;
    }

    /** The sources' own state after the operation: the cutscene's NPCs and the dialogue's fields. */
    @SuppressWarnings("unchecked")
    private static JSONObject view() {
        JSONObject v = new JSONObject();
        if (W.cutscene != null) {
            JSONArray npcs = new JSONArray();
            for (NPC n : W.cutscene.getNPCS()) npcs.add(W.label(n));
            v.put("npcs", npcs);
        }
        if (W.dialogue != null) {
            v.put("cutscene", W.label(W.field(W.dialogue, "cutscene")));
            v.put("npc", W.label(W.dialogue.oracleNpc()));
            v.put("other", W.label(W.field(W.dialogue, "other")));
            v.put("grubfoot", W.label(W.field(W.dialogue, "grubfoot")));
            v.put("dialIndex", W.field(W.dialogue, "dialIndex"));
            v.put("index", W.field(W.dialogue, "index"));
            Object type = W.field(W.dialogue, "type");
            v.put("type", type == null ? null : ((GrubFoot) type).name());
            v.put("quest", W.field(W.dialogue, "quest") != null);
        }
        return v;
    }

    private static String failure(RuntimeException e) {
        if (e instanceof NullPointerException) return "Null";
        if (e instanceof ClassCastException) return "Cast";
        if (e instanceof ArrayIndexOutOfBoundsException || e instanceof IndexOutOfBoundsException) return "Index";
        return e.getClass().getName();
    }

    private static int number(JSONObject op, String key) { return ((Number) op.get(key)).intValue(); }

    private static Object loc(Location l) { return l == null ? null : W.list(l.getX(), l.getY(), l.getZ()); }

    private static Location location(JSONArray a) {
        return new Location(((Number) a.get(0)).intValue(), ((Number) a.get(1)).intValue(), ((Number) a.get(2)).intValue());
    }

    private static void base() {
        if (W.cutscene == null) return;
        JSONArray b = (JSONArray) W.state.get("base");
        W.cutscene.oracleBase(b == null ? null : location(b));
    }

    /** The general an open passes: the cutscene's second NPC (Wartface), or the case's "general" where it says. */
    private static NPC talker() {
        if (W.cutscene != null && W.cutscene.getNPCS().size() > 1) return W.cutscene.getNPCS().get(1);
        return new NPC(W.number("general"), location((JSONArray) W.state.get("npcLoc")));
    }

    private static Node node(JSONObject op) {
        int id = number(op, "id");
        if ("item".equals(op.get("node"))) return new Item(id);
        return new Scenery(id, location((JSONArray) W.state.get("npcLoc")));
    }

    @SuppressWarnings("unchecked")
    private static Object step(JSONObject op) throws Throwable {
        String kind = (String) op.get("op");
        switch (kind) {
            case "proto":
                proto = new GDiplomacyCutscene();
                return W.list(proto.getName(), proto.getClass().getName(), proto.isFade());
            case "register":
                proto.register();
                return null;
            case "instance":
                W.cutscene = (CutscenePlugin) proto.newInstance(W.player);
                base();
                return W.list(W.cutscene.getName(), W.cutscene.getClass().getName(), W.label(W.cutscene.oraclePlayer()));
            case "configure":
                W.cutscene.configure();
                return W.cutscene.oracleRegion() == null ? null : W.cutscene.oracleRegion().getId();
            case "start":
                return W.cutscene.start(W.player, Boolean.TRUE.equals(op.get("login")));
            case "open":
                W.cutscene.open();
                return null;
            case "spawn":
                return loc(W.cutscene.getSpawnLocation());
            case "startLoc":
                return loc(W.cutscene.getStartLocation());
            case "dialogue": {
                W.dialogue = new GDiplomacyCutscene.GoblinGeneralDialogue().newInstance(W.player);
                JSONArray ids = new JSONArray();
                for (int id : W.dialogue.getIds()) ids.add(id);
                return W.list(W.dialogue.getClass().getName(), ids);
            }
            case "dOpen": {
                String arg = (String) op.get("arg");
                switch (arg) {
                    case "none": return W.dialogue.open();
                    case "null": return W.dialogue.open((Object) null);
                    case "npc": return W.dialogue.open(talker());
                    case "npcOther": return W.dialogue.open(talker(), "other");
                    case "npcNull": return W.dialogue.open(talker(), null);
                    default: return W.dialogue.open(talker(), W.cutscene);
                }
            }
            case "handle":
                return W.dialogue.handle(0, op.containsKey("button") ? number(op, "button") : 0);
            case "stage":
                W.dialogue.oracleSetStage(number(op, "stage"));
                return null;
            case "pulse": {
                int n = number(op, "n");
                if (n >= W.pulses.size()) return "no pulse";
                return W.pulses.get(n).pulse();
            }
            case "plugin":
                plugin = (GoblinDiplomacyPlugin) new GoblinDiplomacyPlugin().newInstance(null);
                return null;
            case "option":
                return plugin.handle(W.player, node(op), (String) op.get("option"));
            case "isWalk":
                return W.list(plugin.isWalk(), plugin.isWalk(W.player, node(op)));
            case "mail":
                mail = (GoblinDiplomacyPlugin.GoblinMailPlugin) new GoblinDiplomacyPlugin.GoblinMailPlugin().newInstance(null);
                return null;
            case "use":
                return mail.handle(new NodeUsageEvent(W.player, new Item(number(op, "used")), new Item(number(op, "with"))));
            case "forConfig":
                return GrubFoot.forConfig(W.player).name();
            case "setConfig":
                GrubFoot.valueOf((String) op.get("type")).setConfig(W.player);
                return null;
            case "set":
                W.state.putAll((JSONObject) new JSONParser().parse(((JSONObject) op.get("state")).toJSONString()));
                if (((JSONObject) op.get("state")).containsKey("base")) base();
                return null;
            default:
                throw new IllegalArgumentException(kind);
        }
    }
}
