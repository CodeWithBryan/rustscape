package oracle;

import content.global.skill.cooking.CakeListener;
import content.global.skill.cooking.ChocolateBarCutter;
import content.global.skill.cooking.CoconutListener;
import content.global.skill.cooking.DoughMakingListener;
import content.global.skill.cooking.MakeStewPlugin;
import content.global.skill.cooking.NettleTeaListener;
import content.global.skill.cooking.SaucyKebabListener;
import content.global.skill.cooking.SkeweredFoodListener;
import content.global.skill.cooking.TeaInteraction;
import content.global.skill.cooking.WatermelonSliceListener;
import content.global.skill.cooking.WineFermentListener;
import content.global.skill.cooking.dairy.DairyChurnDialogue;
import content.global.skill.cooking.dairy.DairyChurnOptionPlugin;
import content.global.skill.cooking.recipe.ChocolateCakeListener;
import content.global.skill.cooking.recipe.CurryListener;
import content.global.skill.cooking.recipe.HangoverRecipe;
import content.global.skill.cooking.recipe.OomlieWrapListener;
import content.global.skill.cooking.recipe.PieListener;
import content.global.skill.cooking.recipe.PieShellListener;
import content.global.skill.cooking.recipe.PizzaListener;
import content.global.skill.cooking.recipe.PotatoListener;
import content.global.skill.cooking.recipe.StewListener;
import content.global.skill.cooking.recipe.ToppingListener;
import core.game.dialogue.DialoguePlugin;
import core.game.interaction.InteractionListener;
import core.game.interaction.NodeUsageEvent;
import core.game.interaction.OptionHandler;
import core.game.node.Node;
import core.game.node.entity.player.Player;
import core.game.node.item.Item;
import core.plugin.Plugin;
import java.io.BufferedReader;
import java.io.InputStreamReader;
import java.io.PrintStream;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Paths;
import java.util.Map;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;
import org.json.simple.parser.JSONParser;

/** Drives the unmodified cooking recipe sources over the recording world, one JSON case per line. */
public final class Oracle {
    public static final Player PLAYER = new Player();
    private static final JSONArray ERRORS = new JSONArray();

    /** A scenery node of an id. */
    private static final class Scenery extends Node {
        private final int id;
        Scenery(int id) { this.id = id; }
        @Override public int getId() { return id; }
    }

    @SuppressWarnings("unchecked")
    private static void define(InteractionListener listener) {
        W.owner = listener.getClass().getSimpleName();
        try {
            listener.defineListeners();
        } catch (RuntimeException e) {
            // ClassScanner logs the failure and skips the class's remaining registrations.
            JSONArray row = new JSONArray();
            row.add(W.owner);
            row.add(e.getClass().getName());
            ERRORS.add(row);
        }
    }

    private static void plugin(Plugin<Object> plugin) {
        try {
            plugin.newInstance(null);
        } catch (Throwable t) {
            throw new IllegalStateException(t);
        }
    }

    public static void main(String[] args) throws Exception {
        JSONParser parser = new JSONParser();
        JSONObject names = (JSONObject) parser.parse(new String(Files.readAllBytes(Paths.get(args[0])), StandardCharsets.UTF_8));
        for (Object o : names.entrySet()) {
            Map.Entry<?, ?> e = (Map.Entry<?, ?>) o;
            W.names.put(Integer.parseInt((String) e.getKey()), (String) e.getValue());
        }
        // ClassScanner order (scan.contentInterfaces, then scan.initializable); CookingRewrite and
        // the brewing listeners register item-on-scenery keys only and are left out.
        define(new CakeListener());
        define(new CoconutListener());
        define(new DoughMakingListener());
        define(new NettleTeaListener());
        define(new SaucyKebabListener());
        define(new SkeweredFoodListener());
        define(new TeaInteraction());
        define(new WatermelonSliceListener());
        define(new WineFermentListener());
        define(new ChocolateCakeListener());
        define(new CurryListener());
        define(new HangoverRecipe());
        define(new OomlieWrapListener());
        define(new PieListener());
        define(new PieShellListener());
        define(new PizzaListener());
        define(new PotatoListener());
        define(new StewListener());
        define(new ToppingListener());
        plugin(new ChocolateBarCutter());
        plugin(new MakeStewPlugin());
        DialoguePlugin churn = new DairyChurnDialogue();
        for (int id : churn.getIds()) W.dialogues.put(id, churn);
        plugin(new DairyChurnOptionPlugin());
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
    private static JSONArray run(JSONObject c) {
        W.state = (JSONObject) copy(c.get("state"));
        W.handler = null;
        W.file = null;
        W.plugin = null;
        W.pulse = null;
        W.world = null;
        W.scripts.clear();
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
        if (e instanceof IndexOutOfBoundsException) return "Index";
        if (e instanceof ClassCastException) return "Cast";
        if (e instanceof ArithmeticException) return "Arithmetic";
        return e.getClass().getName();
    }

    private static int number(JSONObject op, String key) { return ((Number) op.get(key)).intValue(); }

    private static int number(JSONObject op, String key, int fallback) { return op.containsKey(key) ? number(op, key) : fallback; }

    private static boolean has(int[] ids, int id) {
        for (int i : ids) if (i == id) return true;
        return false;
    }

    private static Item item(JSONObject op, String prefix) {
        Item item = new Item(number(op, prefix), number(op, prefix + "Amount", 1));
        item.setSlot(number(op, prefix + "Slot", -1));
        return item;
    }

    @SuppressWarnings("unchecked")
    private static Object step(JSONObject op) {
        String kind = (String) op.get("op");
        switch (kind) {
            case "registrations": {
                JSONArray all = new JSONArray();
                for (W.Registration r : W.registrations) {
                    JSONArray row = new JSONArray(), used = new JSONArray(), with = new JSONArray();
                    for (int i : r.used) used.add(i);
                    for (int i : r.with) with.add(i);
                    row.add(r.owner); row.add(r.type); row.add(used); row.add(with); row.add(r.single);
                    all.add(row);
                }
                JSONArray handlers = new JSONArray();
                for (W.Handler h : W.handlers) {
                    JSONArray row = new JSONArray(), allowed = new JSONArray();
                    for (int i : h.handler.allowedNodes) allowed.add(i);
                    row.add(h.handler.getClass().getSimpleName()); row.add(h.id); row.add(h.type); row.add(allowed);
                    handlers.add(row);
                }
                JSONArray options = new JSONArray();
                for (Map.Entry<Integer, Map<String, Object>> e : W.scenery.entrySet())
                    for (Map.Entry<String, Object> o : e.getValue().entrySet()) {
                        JSONArray row = new JSONArray();
                        row.add(e.getKey()); row.add(o.getKey()); row.add(o.getValue().getClass().getSimpleName());
                        options.add(row);
                    }
                JSONArray dialogues = new JSONArray();
                for (Map.Entry<Integer, DialoguePlugin> e : W.dialogues.entrySet()) {
                    JSONArray row = new JSONArray();
                    row.add(e.getKey()); row.add(e.getValue().getClass().getSimpleName());
                    dialogues.add(row);
                }
                JSONObject result = new JSONObject();
                result.put("listeners", all);
                result.put("errors", ERRORS);
                result.put("handlers", handlers);
                result.put("options", options);
                result.put("dialogues", dialogues);
                return result;
            }
            case "set":
                W.state.putAll((JSONObject) copy(op.get("state")));
                return null;
            case "use": {
                // InteractionListeners.run's lookup: the pair as used, then flipped.
                Item used = item(op, "used"), with = item(op, "with");
                W.Registration r = W.useWith.get(used.getId() + ":" + with.getId() + ":" + core.game.interaction.IntType.ITEM.ordinal());
                if (r != null) {
                    W.emit("listener", r.owner);
                    return r.handler.invoke(PLAYER, used, with);
                }
                r = W.useWith.get(with.getId() + ":" + used.getId() + ":" + core.game.interaction.IntType.ITEM.ordinal());
                if (r != null) {
                    W.emit("listener", r.owner);
                    return r.handler.invoke(PLAYER, with, used);
                }
                return "unhandled";
            }
            case "handler": {
                // A UseWithHandler registered for the target id and type whose allowed nodes hold the used item.
                int used = number(op, "used"), with = number(op, "with"), type = number(op, "type");
                for (W.Handler h : W.handlers)
                    if (h.id == with && h.type == type && has(h.handler.allowedNodes, used)) {
                        Node target = type == 0 ? new Item(with) : new Scenery(with);
                        return h.handler.handle(new NodeUsageEvent(PLAYER, 0, new Item(used), target));
                    }
                return "unhandled";
            }
            case "option": {
                int id = number(op, "id");
                String option = (String) op.get("option");
                Map<String, Object> handlers = W.scenery.get(id);
                Object h = handlers == null ? null : handlers.get("option:" + option);
                if (h == null) return "unhandled";
                return ((OptionHandler) h).handle(PLAYER, new Scenery(id), option);
            }
            case "file":
                if (W.file == null) return "no file";
                W.file.handle(0, number(op, "button"));
                return null;
            case "plugin":
                if (W.plugin == null) return "no plugin";
                return W.plugin.handle(number(op, "interface"), number(op, "button"));
            case "pulse": {
                // The pulse's answer, then the delay and running flag it leaves.
                if (W.pulse == null) return "no pulse";
                JSONArray row = new JSONArray();
                row.add(W.pulse.pulse()); row.add(W.pulse.getDelay()); row.add(W.pulse.isRunning());
                return row;
            }
            case "stop": {
                if (W.pulse == null) return "no pulse";
                W.pulse.stop();
                JSONArray row = new JSONArray();
                row.add(W.pulse.getDelay()); row.add(W.pulse.isRunning());
                return row;
            }
            case "world": {
                if (W.world == null) return "no pulse";
                JSONArray row = new JSONArray();
                row.add(W.world.pulse()); row.add(W.world.getDelay());
                return row;
            }
            case "create":
                if (W.handler == null) return "no handler";
                W.handler.create(number(op, "amount"), number(op, "index"));
                return null;
            case "getAll":
                if (W.handler == null) return "no handler";
                return W.handler.getAll(number(op, "index"));
            case "script": {
                int n = op.containsKey("n") ? number(op, "n") : W.scripts.size() - 1;
                if (n < 0 || n >= W.scripts.size()) return "no script";
                return W.scripts.get(n).invoke(number(op, "stage"));
            }
            default:
                throw new IllegalArgumentException(kind);
        }
    }

    /** A deep copy through the JSON text, so a case never shares state. */
    private static Object copy(Object value) {
        try {
            JSONObject wrap = new JSONObject();
            wrap.put("v", value);
            return ((JSONObject) new JSONParser().parse(wrap.toJSONString())).get("v");
        } catch (org.json.simple.parser.ParseException e) {
            throw new IllegalStateException(e);
        }
    }
}
