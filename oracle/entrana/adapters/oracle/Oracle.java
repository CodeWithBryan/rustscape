package oracle;

import core.cache.def.impl.ItemDefinition;
import core.game.node.entity.player.Player;
import java.io.BufferedReader;
import java.io.InputStreamReader;
import java.io.PrintStream;
import java.nio.charset.StandardCharsets;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;
import org.json.simple.parser.JSONParser;

/** Drives the pinned ItemDefinition.canEnterEntrana and isAllowedOnEntrana over the recording world. */
public final class Oracle {
    public static void main(String[] args) throws Throwable {
        JSONParser parser = new JSONParser();
        BufferedReader in = new BufferedReader(new InputStreamReader(System.in, StandardCharsets.UTF_8));
        PrintStream out = new PrintStream(System.out, false, "UTF-8");
        Player player = new Player();
        for (String line; (line = in.readLine()) != null; ) {
            if (line.isEmpty()) continue;
            JSONObject c = (JSONObject) parser.parse(line);
            W.state = (JSONObject) c.get("state");
            JSONArray results = new JSONArray();
            for (Object o : (JSONArray) c.get("ops")) {
                JSONObject op = (JSONObject) o;
                W.trace = new JSONArray();
                JSONObject result = new JSONObject();
                try {
                    switch ((String) op.get("op")) {
                        case "enter": result.put("result", ItemDefinition.canEnterEntrana(player)); break;
                        case "allowed": result.put("result", ItemDefinition.forId(((Number) op.get("id")).intValue()).isAllowedOnEntrana()); break;
                        default: throw new IllegalArgumentException((String) op.get("op"));
                    }
                } catch (RuntimeException e) {
                    result.put("throws", e instanceof NullPointerException ? "Null" : e.getClass().getName());
                }
                result.put("trace", W.trace);
                results.add(result);
            }
            c.put("expected", results);
            out.println(c.toJSONString());
        }
        out.flush();
    }
}
