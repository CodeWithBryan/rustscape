package oracle;

import content.region.kandarin.feldip.gutanoth.handlers.BogrogPlugin;
import core.game.dialogue.DialoguePlugin;
import core.game.node.entity.npc.NPC;
import core.game.node.entity.player.Player;
import core.plugin.Plugin;
import java.io.BufferedReader;
import java.io.InputStreamReader;
import java.nio.charset.StandardCharsets;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;
import org.json.simple.parser.JSONParser;

/**
 * Runs each case: the world (the Summoning level, the inventory, the note
 * ids, an injected failure) and the operations, each answering its result
 * or the failure's kind, the recorded calls and the dialogue's stage.
 */
public final class Oracle {
    private static BogrogPlugin plugin;
    private static DialoguePlugin proto;
    private static DialoguePlugin dialogue;

    public static void main(String[] args) throws Exception {
        BufferedReader in = new BufferedReader(new InputStreamReader(System.in, StandardCharsets.UTF_8));
        JSONParser parser = new JSONParser();
        String line;
        while ((line = in.readLine()) != null) {
            if (line.isEmpty()) continue;
            JSONObject c = (JSONObject) parser.parse(line);
            System.out.println(run(c).toJSONString());
        }
    }

    @SuppressWarnings("unchecked")
    static JSONObject run(JSONObject c) {
        W.state = (JSONObject) c.get("state");
        W.reset();
        JSONObject fail = (JSONObject) W.state.get("fail");
        W.failName = fail == null ? null : (String) fail.get("name");
        W.failAt = fail == null ? 0 : ((Number) fail.get("at")).longValue();
        W.slots = new int[28][];
        for (Object o : (JSONArray) W.state.get("inventory")) {
            JSONArray s = (JSONArray) o;
            W.slots[((Number) s.get(0)).intValue()] = new int[] { ((Number) s.get(1)).intValue(), ((Number) s.get(2)).intValue() };
        }
        W.player = new Player();
        plugin = null;
        proto = null;
        dialogue = null;
        JSONArray expected = new JSONArray();
        for (Object o : (JSONArray) c.get("ops")) {
            JSONObject op = (JSONObject) o;
            W.trace = new JSONArray();
            JSONObject result = new JSONObject();
            try {
                Object value = step(op);
                result.put("result", value);
            } catch (Throwable t) {
                result.put("throws", kind(t));
            }
            result.put("trace", W.trace);
            result.put("stage", dialogue == null ? null : (long) dialogue.getStage());
            result.put("inventory", inventory());
            expected.add(result);
        }
        JSONObject out = new JSONObject();
        out.put("id", c.get("id"));
        out.put("state", c.get("state"));
        out.put("ops", c.get("ops"));
        out.put("expected", expected);
        return out;
    }

    @SuppressWarnings("unchecked")
    static JSONArray inventory() {
        JSONArray all = new JSONArray();
        for (int i = 0; i < W.slots.length; i++) {
            if (W.slots[i] != null) all.add(W.list((long) i, (long) W.slots[i][0], (long) W.slots[i][1]));
        }
        return all;
    }

    @SuppressWarnings("unchecked")
    static Object step(JSONObject op) throws Throwable {
        String name = (String) op.get("op");
        switch (name) {
            case "register": {
                plugin = new BogrogPlugin();
                Plugin<Object> p = plugin.newInstance(null);
                return p == plugin;
            }
            case "proto": {
                // The dialogue ClassScanner.definePlugin was given (an inner class of the plugin).
                proto = (DialoguePlugin) W.defined;
                return proto == null ? null : proto.getClass().getName();
            }
            case "option":
                return plugin.handle(W.player, new NPC(4472), (String) op.get("name"));
            case "select": {
                if (W.select == null) return "none";
                W.select.invoke(((Number) op.get("slot")).intValue(), ((Number) op.get("index")).intValue());
                return null;
            }
            case "input": {
                if (W.input == null) return "none";
                W.input.invoke(op.get("value") instanceof Number ? (Object) ((Number) op.get("value")).intValue() : op.get("value"));
                return null;
            }
            case "dOpen": {
                dialogue = proto.newInstance(W.player);
                String arg = (String) op.get("arg");
                Object[] args = arg.equals("none") ? new Object[0]
                        : arg.equals("other") ? new Object[] { "x" }
                        : new Object[] { new NPC(((Number) op.get("npc")).intValue()) };
                return dialogue.open(args);
            }
            case "dHandle":
                return dialogue.handle(((Number) op.get("iface")).intValue(), ((Number) op.get("button")).intValue());
            default:
                throw new IllegalArgumentException(name);
        }
    }

    static String kind(Throwable t) {
        if (t instanceof NullPointerException) return "Null";
        if (t instanceof ClassCastException) return "ClassCast";
        if (t instanceof ArrayIndexOutOfBoundsException) return "Index";
        if (t instanceof IllegalStateException && t.getMessage() != null && t.getMessage().startsWith("injected ")) return "Injected";
        return t.getClass().getName() + ": " + t.getMessage();
    }
}
