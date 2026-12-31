package oracle;

import content.region.misthalin.varrock.quest.demonslayer.DemonSlayer;
import content.region.misthalin.varrock.quest.demonslayer.DemonSlayerCutscene;
import content.region.misthalin.varrock.quest.demonslayer.GypsyArisDialogue;
import content.region.misthalin.varrock.quest.demonslayer.WallyCutscenePlugin;
import core.game.activity.CutscenePlugin;
import core.game.node.entity.Entity;
import core.game.node.entity.npc.AbstractNPC;
import core.game.node.entity.npc.NPC;
import core.game.world.map.Location;
import java.io.BufferedReader;
import java.io.InputStreamReader;
import java.io.PrintStream;
import java.nio.charset.StandardCharsets;
import java.util.Map;
import java.util.TreeMap;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;
import org.json.simple.parser.JSONParser;

/** Drives the unmodified DemonSlayerCutscene (with DarkWizardNPC, DelrithNPC, DelrithDialoguePlugin and
 * DenathDialogue), WallyCutscenePlugin and GypsyArisDialogue over the recording world, one JSON case per line. */
public final class Oracle {
    private static CutscenePlugin proto;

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
        W.reset((JSONObject) new JSONParser().parse(((JSONObject) c.get("state")).toJSONString()));
        AbstractNPC.oracleReset();
        proto = null;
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

    /** The sources' own state after the operation: the cutscene's NPCs, Delrith and stone table, the dialogue's
     * fields and the player's attributes. */
    @SuppressWarnings("unchecked")
    private static JSONObject view() {
        JSONObject v = new JSONObject();
        if (W.cutscene != null) {
            JSONArray npcs = new JSONArray();
            for (NPC n : W.cutscene.getNPCS()) npcs.add(W.label(n));
            v.put("npcs", npcs);
            if (W.cutscene instanceof DemonSlayerCutscene) {
                DemonSlayerCutscene d = (DemonSlayerCutscene) W.cutscene;
                v.put("delrith", W.label(d.delrith));
                v.put("stoneTable", W.label(d.stoneTable));
            }
        }
        if (W.dialogue != null) {
            v.put("npc", W.label(W.dialogue.oracleNpc()));
            v.put("cutscene", W.label(W.field(W.dialogue, "cutscene")));
            if (W.dialogue instanceof GypsyArisDialogue) {
                v.put("wally", W.label(W.field(W.dialogue, "wally")));
                v.put("quest", W.field(W.dialogue, "quest") != null);
            }
            if (W.dialogue instanceof DemonSlayerCutscene.DelrithDialoguePlugin) {
                v.put("counter", W.field(W.dialogue, "counter"));
                v.put("incantation", W.field(W.dialogue, "incantation").toString());
            }
        }
        JSONObject attrs = new JSONObject();
        for (Map.Entry<String, Object> e : new TreeMap<>(W.playerAttrs).entrySet()) attrs.put(e.getKey(), W.label(e.getValue()));
        v.put("attrs", attrs);
        return v;
    }

    private static String failure(RuntimeException e) {
        if (e instanceof NullPointerException) return "Null";
        if (e instanceof ClassCastException) return "Cast";
        if (e instanceof ArrayIndexOutOfBoundsException || e instanceof IndexOutOfBoundsException) return "Index";
        return e.getClass().getName();
    }

    private static int number(JSONObject op, String key) { return ((Number) op.get(key)).intValue(); }

    private static Object loc(Location l) { return W.label(l); }

    private static void base() {
        if (W.cutscene == null) return;
        JSONArray b = (JSONArray) W.state.get("base");
        W.cutscene.oracleBase(b == null ? null : new Location(((Number) b.get(0)).intValue(), ((Number) b.get(1)).intValue(), ((Number) b.get(2)).intValue()));
    }

    /** The NPC an open passes: the cutscene's fourth NPC for Denath where there is one, else a new NPC of the case's
     * "talker" at its "npcLoc". */
    private static NPC talker() {
        if (W.dialogue instanceof DemonSlayerCutscene.DenathDialogue && W.cutscene != null && W.cutscene.getNPCS().size() > 3) {
            return W.cutscene.getNPCS().get(3);
        }
        return new NPC(W.number("talker"), W.location("npcLoc"));
    }

    private static Entity who(JSONObject op) {
        if ("npc".equals(op.get("who"))) return new NPC(W.number("talker"), W.location("npcLoc"));
        return W.player;
    }

    private static NPC listed(int i) { return W.cutscene.getNPCS().get(i); }

    @SuppressWarnings("unchecked")
    private static Object step(JSONObject op) throws Throwable {
        String kind = (String) op.get("op");
        switch (kind) {
            case "proto":
                proto = "wally".equals(op.get("which")) ? new WallyCutscenePlugin() : new DemonSlayerCutscene();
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
            case "end":
                W.cutscene.end();
                return null;
            case "fade":
                W.cutscene.fade();
                return null;
            case "spawn":
                return loc(W.cutscene.getSpawnLocation());
            case "startLoc":
                return loc(W.cutscene.getStartLocation());
            case "enter":
                return W.cutscene.enter(who(op));
            case "leave":
                return W.cutscene.leave(who(op), Boolean.TRUE.equals(op.get("logout")));
            case "locUpdate":
                W.cutscene.locationUpdate(who(op), null);
                return null;
            case "dialogue": {
                String which = (String) op.get("kind");
                if ("gypsy".equals(which)) W.dialogue = new GypsyArisDialogue().newInstance(W.player);
                else if ("delrith".equals(which)) W.dialogue = new DemonSlayerCutscene.DelrithDialoguePlugin().newInstance(W.player);
                else W.dialogue = new DemonSlayerCutscene.DenathDialogue().newInstance(W.player);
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
                    case "nullCutscene": return W.dialogue.open(null, W.cutscene);
                    case "otherCutscene": return W.dialogue.open("other", W.cutscene);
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
            case "death": {
                NPC delrith = ((DemonSlayerCutscene) W.cutscene).delrith;
                if (delrith == null) return "no delrith";
                delrith.finalizeDeath("none".equals(op.get("killer")) ? null : W.player);
                return delrith.getId();
            }
            case "wizardInit":
                listed(number(op, "n")).init();
                return null;
            case "wizardTick":
                listed(number(op, "n")).tick();
                return null;
            case "incantation":
                return DemonSlayer.getIncantation(W.player);
            case "generate":
                return DemonSlayer.generateIncantation(W.player);
            case "set":
                W.state.putAll((JSONObject) new JSONParser().parse(((JSONObject) op.get("state")).toJSONString()));
                if (((JSONObject) op.get("state")).containsKey("base")) base();
                return null;
            default:
                throw new IllegalArgumentException(kind);
        }
    }
}
