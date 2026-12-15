package oracle;

import content.minigame.gnomecooking.GCCompletionDialogue;
import content.minigame.gnomecooking.GnomeCookingJob;
import core.game.component.Component;
import core.game.component.ComponentPlugin;
import core.game.dialogue.DialoguePlugin;
import core.game.interaction.NodeUsageEvent;
import core.game.interaction.OptionHandler;
import core.game.interaction.UseWithHandler;
import core.game.node.Node;
import core.game.node.entity.player.Player;
import core.game.node.item.Item;
import core.game.node.scenery.Scenery;
import core.game.system.task.Pulse;
import core.plugin.Plugin;
import java.io.BufferedReader;
import java.io.InputStreamReader;
import java.io.PrintStream;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.List;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;
import org.json.simple.parser.JSONParser;

/** Drives the unmodified gnome cooking classes over the recording world, one JSON case per line. */
public final class Oracle {
    public static void main(String[] args) throws Throwable {
        JSONParser parser = new JSONParser();
        // A pulse body that throws is printed by Pulse.update; the log is not part of the corpus.
        System.setErr(new PrintStream(java.io.OutputStream.nullOutputStream()));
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

    /** DialogueInterpreter.open(key, args...): the registered plugin's new instance, opened (false when open fails). */
    public static boolean open(Player player, int key, Object... args) {
        W.emit("openDialogue", player.index, key);
        if (args.length < 1) args = new Object[] { key };
        DialoguePlugin plugin = W.registry.get(key);
        if (plugin == null) return false;
        DialoguePlugin dialogue = plugin.newInstance(player);
        W.dialogues.put(player.index, dialogue);
        if (dialogue == null || !dialogue.open(args)) {
            W.dialogues.remove(player.index);
            return false;
        }
        return true;
    }

    @SuppressWarnings("unchecked")
    private static JSONArray run(JSONObject c) throws Exception {
        // A copy: "set" changes the world, never the case as written out.
        JSONObject state = (JSONObject) new JSONParser().parse(((JSONObject) c.get("state")).toJSONString());
        W.reset(state);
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

    public static String failure(Throwable e) {
        if (e instanceof NullPointerException) return "Null";
        if (e instanceof IndexOutOfBoundsException) return "Index";
        if (e instanceof ClassCastException) return "Cast";
        return e.getClass().getName();
    }

    private static Player player(JSONObject op) {
        return W.players.get(((Number) op.getOrDefault("player", 0L)).intValue());
    }

    private static int num(JSONObject op, String key) { return ((Number) op.get(key)).intValue(); }

    private static Item item(Object value) {
        JSONArray a = (JSONArray) value;
        return new Item(((Number) a.get(0)).intValue(), ((Number) a.get(1)).intValue());
    }

    /** The scanned classes in the class scan's order (scan.initializable). */
    static final String[] SCAN = {
        "content.minigame.gnomecooking.DeliveryBoxHandler",
        "content.minigame.gnomecooking.GCRewardTokenHandler",
        "content.minigame.gnomecooking.GCRewardTokenHandler$RewardTokenActivationDialogue",
        "content.minigame.gnomecooking.battas.GnomeBattaCooker",
        "content.minigame.gnomecooking.battas.GnomeBattaDishFiller",
        "content.minigame.gnomecooking.battas.GnomeBattaGarnisher",
        "content.minigame.gnomecooking.battas.GnomeBattaInterface",
        "content.minigame.gnomecooking.battas.GnomeBattaPrepareHandler",
        "content.minigame.gnomecooking.bowls.GnomeBowlCooker",
        "content.minigame.gnomecooking.bowls.GnomeBowlGarnisher",
        "content.minigame.gnomecooking.bowls.GnomeBowlInterface",
        "content.minigame.gnomecooking.bowls.GnomeBowlPrepareHandler",
        "content.minigame.gnomecooking.bowls.GnomebowlMouldFiller",
        "content.minigame.gnomecooking.cocktails.CocktailCooker",
        "content.minigame.gnomecooking.cocktails.CocktailFinisher",
        "content.minigame.gnomecooking.cocktails.CocktailShakerHandler",
        "content.minigame.gnomecooking.cocktails.GnomeCocktailInterface",
        "content.minigame.gnomecooking.cocktails.PourMixerPlugin",
        "content.minigame.gnomecooking.crunchies.GnomeCrunchyCooker",
        "content.minigame.gnomecooking.crunchies.GnomeCrunchyGarnisher",
        "content.minigame.gnomecooking.crunchies.GnomeCrunchyInterface",
        "content.minigame.gnomecooking.crunchies.GnomeCrunchyPrepareHandler",
        "content.minigame.gnomecooking.crunchies.GnomeCrunchyTrayFiller",
        "content.region.kandarin.gnomestronghold.dialogue.AluftGianneJrDialogue",
        "content.region.kandarin.gnomestronghold.dialogue.AluftGianneSnrDialogue",
        "content.region.kandarin.gnomestronghold.dialogue.BlurberryDialogue",
    };

    /** The class scan's registration of one class: a DialoguePlugin init()ed, any other plugin newInstance(null)d. */
    @SuppressWarnings("unchecked")
    private static void define(String name) throws Throwable {
        Object plugin = Class.forName(name).getDeclaredConstructor().newInstance();
        if (plugin instanceof DialoguePlugin) ((DialoguePlugin) plugin).init();
        else ((Plugin<Object>) plugin).newInstance(null);
    }

    @SuppressWarnings("unchecked")
    private static Object step(JSONObject op) {
        String kind = (String) op.get("op");
        try {
            switch (kind) {
                case "setup":
                    // Every class registered, the trace dropped (the "define" cases record it).
                    for (String name : SCAN) define(name);
                    W.trace = new JSONArray();
                    return null;
                case "define":
                    define((String) op.get("class"));
                    return null;
                case "set": {
                    JSONObject changes = (JSONObject) op.get("state");
                    Object who = op.get("player");
                    (who == null ? W.state : W.player(((Number) who).intValue())).putAll(changes);
                    return null;
                }
                case "attr": {
                    // An attribute set outside the content (a declared value, or removed with null).
                    Object v = op.get("value");
                    if (v == null) W.attributes.get(player(op).index).remove((String) op.get("key"));
                    else W.attributes.get(player(op).index).put((String) op.get("key"), W.value(v));
                    return null;
                }
                case "use": {
                    // UseWithHandler.handle of the handler at "use:with:type" with the used item and the node.
                    int type = ((Number) op.getOrDefault("type", 0L)).intValue();
                    Item withItem = item(op.get("with"));
                    Object handler = W.options.get("use:" + withItem.getId() + ":" + type);
                    if (handler == null) return "none";
                    Node with = type == 0 ? withItem : new Scenery(withItem.getId());
                    return ((UseWithHandler) handler).handle(new NodeUsageEvent(player(op), 0, item(op.get("used")), with));
                }
                case "option": {
                    Item it = item(op.get("item"));
                    String option = (String) op.get("option");
                    Object handler = W.options.get("item:" + it.getId() + ":option:" + option);
                    if (handler == null) return "none";
                    return ((OptionHandler) handler).handle(player(op), it, option);
                }
                case "componentOpen": {
                    Object plugin = W.components.get(num(op, "component"));
                    if (plugin == null) return "none";
                    ((ComponentPlugin) plugin).open(player(op), new Component(num(op, "component")));
                    return null;
                }
                case "button": {
                    Object plugin = W.components.get(num(op, "component"));
                    if (plugin == null) return "none";
                    return ((ComponentPlugin) plugin).handle(player(op), new Component(num(op, "component")),
                            ((Number) op.getOrDefault("opcode", 155L)).intValue(), num(op, "button"), -1, -1);
                }
                case "open":
                    return open(player(op), num(op, "key"));
                case "dialogue": {
                    DialoguePlugin open = W.dialogues.get(player(op).index);
                    if (open == null) return "closed";
                    open.handle(((Number) op.getOrDefault("component", 0L)).intValue(), num(op, "button"));
                    return open.stage;
                }
                case "file": {
                    // GCCompletionDialogue(job): EmptyPlugin's open sets the player and the interpreter hands it
                    // handle(0, 0) at stage 0; the file's stage after.
                    GCCompletionDialogue file = new GCCompletionDialogue(GnomeCookingJob.valueOf((String) op.get("job")));
                    file.setPlayer(player(op));
                    file.setStage(((Number) op.getOrDefault("stage", 0L)).intValue());
                    file.handle(0, 0);
                    return file.getStage();
                }
                case "pulses": {
                    // One pulser round: every pending pulse's update, in submission order; a pulse submitted during
                    // the round runs from the next one.
                    JSONArray done = new JSONArray();
                    List<Pulse> pending = new ArrayList<>(W.pulses);
                    for (Pulse pulse : pending) {
                        boolean finished = pulse.update();
                        boolean gone = finished || !pulse.isRunning();
                        done.add(gone);
                        if (gone) W.pulses.remove(pulse);
                    }
                    return done;
                }
                case "pulseDelays": {
                    JSONArray delays = new JSONArray();
                    for (Pulse pulse : W.pulses) delays.add(pulse.getDelay());
                    return delays;
                }
                default:
                    throw new IllegalArgumentException(kind);
            }
        } catch (RuntimeException e) {
            throw e;
        } catch (Throwable e) {
            throw new RuntimeException(e);
        }
    }
}
