package oracle;

import content.region.misthalin.varrock.quest.romeo.JulietCutscenePlugin;
import content.region.misthalin.varrock.quest.romeo.JulietDialogue;
import content.region.misthalin.varrock.quest.romeo.JulietNPC;
import content.region.misthalin.varrock.quest.romeo.RJCutscenePlugin;
import content.region.misthalin.varrock.quest.romeo.RomeoNPC;
import content.region.misthalin.varrock.quest.romeo.RomeoQuestPlugin;
import core.game.activity.CutscenePlugin;
import core.game.node.entity.npc.AbstractNPC;
import core.game.node.entity.npc.NPC;
import core.game.node.scenery.Scenery;
import core.game.world.map.Location;
import java.io.BufferedReader;
import java.io.InputStreamReader;
import java.io.PrintStream;
import java.nio.charset.StandardCharsets;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;
import org.json.simple.parser.JSONParser;

/** Drives the unmodified Romeo & Juliet cutscenes, dialogues, bushes and NPC classes over the recording world, one
 * JSON case per line. */
public final class Oracle {
    private static CutscenePlugin proto;
    private static RomeoQuestPlugin bushes;
    private static boolean romeo;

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
        bushes = null;
        romeo = !"juliet".equals(c.get("which"));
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

    /** The sources' own state after the operation: the cutscene's NPCs, the dialogue's fields, the bush counter. */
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
            if (romeo) v.put("phill", W.label(W.field(W.dialogue, "phill")));
            else v.put("quest", W.field(W.dialogue, "quest") != null);
        }
        if (bushes != null) v.put("counter", W.field(bushes, "counter"));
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

    /** The case's "base" given to the cutscene instance (null when absent). */
    private static void base() {
        if (W.cutscene == null) return;
        JSONArray b = (JSONArray) W.state.get("base");
        W.cutscene.oracleBase(b == null ? null : location(b));
    }

    /** The NPC an open passes: the cutscene's first NPC, or one made where the case says ("npcLoc"). */
    private static NPC talker() {
        if (W.cutscene != null && !W.cutscene.getNPCS().isEmpty()) return W.cutscene.getNPCS().get(0);
        return new NPC(romeo ? 639 : 637, location((JSONArray) W.state.get("npcLoc")));
    }

    private static CutscenePlugin newProto() {
        return romeo ? new RJCutscenePlugin() : new JulietCutscenePlugin();
    }

    @SuppressWarnings("unchecked")
    private static Object step(JSONObject op) throws Throwable {
        String kind = (String) op.get("op");
        switch (kind) {
            case "proto":
                proto = newProto();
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
            case "fade":
                W.cutscene.fade();
                return null;
            case "spawn":
                return loc(W.cutscene.getSpawnLocation());
            case "startLoc":
                return loc(W.cutscene.getStartLocation());
            case "phil":
                return W.label(romeo ? ((RJCutscenePlugin) W.cutscene).getPhillipia() : ((JulietCutscenePlugin) W.cutscene).getPhillipia());
            case "dialogue": {
                if (romeo) {
                    RJCutscenePlugin outer = proto instanceof RJCutscenePlugin ? (RJCutscenePlugin) proto : new RJCutscenePlugin();
                    W.dialogue = outer.new RomeoDialogue().newInstance(W.player);
                } else {
                    W.dialogue = new JulietDialogue().newInstance(W.player);
                }
                JSONArray ids = new JSONArray();
                for (int id : W.dialogue.getIds()) ids.add(id);
                return W.list(W.dialogue.getClass().getName(), ids);
            }
            case "dOpen": {
                String arg = (String) op.get("arg");
                switch (arg) {
                    case "none": return W.dialogue.open();
                    case "other": return W.dialogue.open("other");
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
                W.dialogue.setStage(number(op, "stage"));
                return null;
            case "pulse": {
                int n = number(op, "n");
                if (n >= W.pulses.size()) return "no pulse";
                return W.pulses.get(n).pulse();
            }
            case "dEnd":
                W.dialogue.end();
                return null;
            case "bushes":
                bushes = (RomeoQuestPlugin) new RomeoQuestPlugin().newInstance(null);
                return null;
            case "bush":
                return bushes.handle(W.player, new Scenery(number(op, "id"), location((JSONArray) op.get("at"))), "pick-from");
            case "hidden":
                return new JulietNPC().isHidden(W.player);
            case "romeoNpc": {
                AbstractNPC npc = new RomeoNPC().construct(639, location((JSONArray) W.state.get("npcLoc")));
                npc.init();
                return W.list(npc.getClass().getName(), W.list(((AbstractNPC) new JulietNPC()).getIds()[0], ((AbstractNPC) new RomeoNPC()).getIds()[0]));
            }
            case "set":
                W.state.putAll((JSONObject) new JSONParser().parse(((JSONObject) op.get("state")).toJSONString()));
                if (((JSONObject) op.get("state")).containsKey("base")) base();
                return null;
            default:
                throw new IllegalArgumentException(kind);
        }
    }
}
