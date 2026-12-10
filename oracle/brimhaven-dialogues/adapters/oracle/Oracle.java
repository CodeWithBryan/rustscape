package oracle;

import content.region.karamja.brimhaven.dialogue.CapnIzzyDialogue;
import content.region.karamja.brimhaven.dialogue.PirateJackieDialogue;
import core.game.dialogue.DialogueFile;
import core.game.node.entity.player.Player;
import java.io.BufferedReader;
import java.io.InputStreamReader;
import java.io.PrintStream;
import java.nio.charset.StandardCharsets;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;
import org.json.simple.parser.JSONParser;

/** Drives CapnIzzyDialogue and PirateJackieDialogue over the recording world, one JSON case per line. */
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

    @SuppressWarnings("unchecked")
    private static JSONArray run(JSONObject c) throws Throwable {
        // A copy: the calls write to the world, the case keeps its declared state.
        W.state = (JSONObject) new JSONParser().parse(((JSONObject) c.get("state")).toJSONString());
        Player player = new Player();
        DialogueFile file = null;
        JSONArray results = new JSONArray();
        for (Object o : (JSONArray) c.get("ops")) {
            JSONObject op = (JSONObject) o;
            W.trace = new JSONArray();
            JSONObject result = new JSONObject();
            try {
                String kind = (String) op.get("op");
                if (kind.equals("open")) {
                    // openDialogue(player, file[, npc]): the file's player is set, its stage is START_DIALOGUE.
                    Object variant = op.get("variant");
                    file = variant == null ? new PirateJackieDialogue() : new CapnIzzyDialogue(((Number) variant).intValue());
                    file.setPlayer(player);
                } else if (kind.equals("handle")) {
                    file.handle(0, ((Number) op.get("button")).intValue());
                } else {
                    throw new IllegalArgumentException(kind);
                }
                result.put("stage", file.getStage());
            } catch (RuntimeException e) {
                result.put("throws", e instanceof NullPointerException ? "Null" : e.getClass().getName());
            }
            result.put("trace", W.trace);
            results.add(result);
        }
        return results;
    }
}
