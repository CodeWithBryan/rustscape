package oracle;

import core.game.interaction.OptionHandler;
import core.game.node.entity.player.Player;
import core.game.node.scenery.Scenery;
import core.game.world.map.Location;
import java.io.BufferedReader;
import java.io.InputStreamReader;
import java.io.PrintStream;
import java.nio.charset.StandardCharsets;
import java.util.HashMap;
import java.util.Map;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;
import org.json.simple.parser.JSONParser;

/** Drives the region access handlers over the recording world, one JSON case per line. */
public final class Oracle {
    private static final Player PLAYER = new Player();
    /** The case's player (the interpreter's player field). */
    public static Player player() { return PLAYER; }
    private static final Map<String, OptionHandler> HANDLERS = new HashMap<>();
    private static final Map<String, core.game.interaction.PluginInteraction> INTERACTIONS = new HashMap<>();
    /** The dialogue the case opened (ClassScanner's prototype's newInstance(player)). */
    private static core.game.dialogue.DialoguePlugin dialogue;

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
        // A copy: the replacements write to the world, the case keeps its declared state.
        W.state = (JSONObject) new JSONParser().parse(((JSONObject) c.get("state")).toJSONString());
        reset();
        JSONArray results = new JSONArray();
        for (Object o : (JSONArray) c.get("ops")) {
            JSONObject op = (JSONObject) o;
            W.trace = new JSONArray();
            JSONObject result = new JSONObject();
            try {
                result.put("result", step(op));
            } catch (RuntimeException e) {
                result.put("throws", e instanceof NullPointerException ? "Null" : e.getClass().getName());
            }
            result.put("trace", W.trace);
            results.add(result);
        }
        return results;
    }

    /** Every case starts from a fresh JVM state: the classes' statics, the NPC mapping, the NPCs and pulses. */
    private static void reset() throws Throwable {
        HANDLERS.clear();
        INTERACTIONS.clear();
        dialogue = null;
        PLAYER.getDialogueInterpreter().dialogue = null;
        PLAYER.getDialogueInterpreter().activeTopics.clear();
        SCENERIES.clear();
        W.npcs.clear();
        W.pulses.clear();
        W.components.clear();
        W.listeners.clear();
        W.defined.clear();
        W.logoutListeners.clear();
        core.game.node.entity.npc.AbstractNPC.reset();
        java.lang.reflect.Field suits = Class.forName("content.region.asgarnia.taverley.handlers.TaverlyDungeonPlugin").getDeclaredField("ARMOUR_SUITS");
        suits.setAccessible(true);
        java.util.Arrays.fill((Object[]) suits.get(null), null);
    }

    /** The case's sceneries by id and tile: one object per click target, as the world keeps it (its charge persists). */
    private static final Map<String, Scenery> SCENERIES = new HashMap<>();

    private static Scenery scenery(JSONObject op) {
        JSONArray at = (JSONArray) op.get("at");
        Location location = Location.create(((Number) at.get(0)).intValue(), ((Number) at.get(1)).intValue(), ((Number) at.get(2)).intValue());
        Object rotation = op.get("rotation");
        int id = ((Number) op.get("node")).intValue();
        int r = rotation == null ? 0 : ((Number) rotation).intValue();
        return SCENERIES.computeIfAbsent(id + "@" + at.toJSONString() + "@" + r, k -> new Scenery(id, location, r));
    }

    private static Object step(JSONObject op) throws Throwable {
        String kind = (String) op.get("op");
        switch (kind) {
            case "register": {
                // ClassScanner: the no-argument constructor, then newInstance(null).
                W.registrations = new JSONArray();
                Object plugin = Class.forName((String) op.get("class")).getDeclaredConstructor().newInstance();
                ((core.plugin.Plugin<Object>) plugin).newInstance(null);
                if (plugin instanceof OptionHandler) HANDLERS.put((String) op.get("class"), (OptionHandler) plugin);
                if (plugin instanceof core.game.interaction.PluginInteraction) INTERACTIONS.put((String) op.get("class"), (core.game.interaction.PluginInteraction) plugin);
                // Grouped by kind, each in registration order: the scenery keys, the NPC option keys, the rest.
                JSONArray grouped = new JSONArray();
                for (Object row : W.registrations) if (((JSONArray) row).get(0) instanceof Number) grouped.add(row);
                for (Object row : W.registrations) if ("npcOption".equals(((JSONArray) row).get(0))) grouped.add(row);
                for (Object row : W.registrations) if (!(((JSONArray) row).get(0) instanceof Number) && !"npcOption".equals(((JSONArray) row).get(0))) grouped.add(row);
                return grouped;
            }
            case "handle":
                if (op.get("player") != null) W.state.put("player", op.get("player"));
                return HANDLERS.get((String) op.get("class")).handle(PLAYER, scenery(op), (String) op.get("option"));
            case "npcHandle": {
                // An NPC option: the handler stored on the NPC's definition, its handle(player, npc, option).
                if (op.get("player") != null) W.state.put("player", op.get("player"));
                JSONArray at = (JSONArray) op.get("at");
                core.game.node.entity.npc.NPC npc = new core.game.node.entity.npc.NPC(((Number) op.get("node")).intValue(),
                        Location.create(((Number) at.get(0)).intValue(), ((Number) at.get(1)).intValue(), ((Number) at.get(2)).intValue()));
                return HANDLERS.get((String) op.get("class")).handle(PLAYER, npc, (String) op.get("option"));
            }
            case "interact":
                // PluginInteractionManager.handle(player, node): the OBJECT plugin's handle.
                if (op.get("player") != null) W.state.put("player", op.get("player"));
                return INTERACTIONS.get((String) op.get("class")).handle(PLAYER, scenery(op));
            case "button": {
                // The component plugin's handle(player, component, opcode, button, slot, itemId).
                if (op.get("player") != null) W.state.put("player", op.get("player"));
                int id = ((Number) op.get("component")).intValue();
                return W.components.get(id).handle(PLAYER, new core.game.component.Component(id), ((Number) op.get("opcode")).intValue(),
                        ((Number) op.get("button")).intValue(), -1, -1);
            }
            case "attribute":
                // A scenery attribute set before the step (by content outside this corpus).
                W.setAttribute((String) op.get("key"), scenery(op));
                return null;
            case "destination": {
                if (op.get("player") != null) W.state.put("player", op.get("player"));
                Location at = HANDLERS.get((String) op.get("class")).getDestination(PLAYER, scenery(op));
                return at == null ? null : W.tile(at);
            }
            case "listen": {
                // ClassScanner's InteractionListener branch: the no-argument constructor, then defineListeners().
                W.registrations = new JSONArray();
                Object listener = Class.forName((String) op.get("class")).getDeclaredConstructor().newInstance();
                ((core.game.interaction.InteractionListener) listener).defineListeners();
                return W.registrations;
            }
            case "listener":
                // A registered handler, invoked with the player and the clicked scenery.
                if (op.get("player") != null) W.state.put("player", op.get("player"));
                return W.listeners.get(((Number) op.get("index")).intValue()).invoke(PLAYER, scenery(op));
            case "cart": {
                // KeldagrimCartMethods' goToKeldagrim(player) or leaveKeldagrimTo(player, dest).
                if (op.get("player") != null) W.state.put("player", op.get("player"));
                JSONArray dest = (JSONArray) op.get("dest");
                if (dest == null) {
                    content.region.misc.keldagrim.handlers.KeldagrimCartMethods.goToKeldagrim(PLAYER);
                } else {
                    content.region.misc.keldagrim.handlers.KeldagrimCartMethods.leaveKeldagrimTo(PLAYER, Location.create(((Number) dest.get(0)).intValue(), ((Number) dest.get(1)).intValue(), ((Number) dest.get(2)).intValue()));
                }
                return null;
            }
            case "ids": {
                // ClassScanner.definePlugin: the prototype's getIds (DialogueInterpreter.add).
                core.game.dialogue.DialoguePlugin proto = (core.game.dialogue.DialoguePlugin) Class.forName((String) op.get("class")).getDeclaredConstructor().newInstance();
                JSONArray ids = new JSONArray();
                for (int id : proto.getIds()) ids.add(id);
                return ids;
            }
            case "init": {
                // ClassScanner's DIALOGUE branch: the no-argument constructor, then init() (DialogueInterpreter.add
                // under each id; RugMerchantDialogue's also defines its RugMerchantPlugin, kept by class name).
                W.registrations = new JSONArray();
                W.defined.clear();
                core.game.dialogue.DialoguePlugin proto = (core.game.dialogue.DialoguePlugin) Class.forName((String) op.get("class")).getDeclaredConstructor().newInstance();
                proto.init();
                for (Object plugin : W.defined) {
                    if (plugin instanceof OptionHandler) HANDLERS.put(plugin.getClass().getName(), (OptionHandler) plugin);
                }
                return W.registrations;
            }
            case "stop":
                // The submitted pulse's stop() (Pulse.update calls it when pulse() answers true).
                W.pulses.get(((Number) op.get("index")).intValue()).stop();
                return null;
            case "logout": {
                // The player's logout: the listener registered under the key, if any.
                kotlin.jvm.functions.Function1<core.game.node.entity.player.Player, kotlin.Unit> listener = W.logoutListeners.get((String) op.get("key"));
                if (listener == null) return false;
                listener.invoke(PLAYER);
                return true;
            }
            case "dialogue": {
                // DialogueInterpreter.open(id, args...): the prototype's newInstance(player), then open(args).
                if (op.get("player") != null) W.state.put("player", op.get("player"));
                core.game.dialogue.DialoguePlugin proto = (core.game.dialogue.DialoguePlugin) Class.forName((String) op.get("class")).getDeclaredConstructor().newInstance();
                dialogue = proto.newInstance(PLAYER);
                PLAYER.getDialogueInterpreter().dialogue = dialogue;
                JSONArray given = (JSONArray) op.get("args");
                Object[] args = new Object[given.size()];
                for (int i = 0; i < args.length; i++) {
                    Object a = given.get(i);
                    if (a instanceof String && ((String) a).startsWith("npc:")) {
                        args[i] = new core.game.node.entity.npc.NPC(Integer.parseInt(((String) a).substring(4)), Location.create(0, 0, 0));
                    } else {
                        args[i] = a;
                    }
                }
                JSONArray out = new JSONArray();
                out.add(dialogue.open(args));
                out.add(dialogue.stage);
                return out;
            }
            case "talk": {
                // The interpreter's handle(interfaceId, buttonId) of the open dialogue.
                if (op.get("player") != null) W.state.put("player", op.get("player"));
                JSONArray out = new JSONArray();
                out.add(dialogue.handle(0, ((Number) op.get("button")).intValue()));
                out.add(dialogue.stage);
                return out;
            }
            case "choose": {
                // The interpreter's handle(0, button): topics, END_DIALOGUE, else the plugin's handle(0, button - 1).
                if (op.get("player") != null) W.state.put("player", op.get("player"));
                PLAYER.getDialogueInterpreter().handle(0, ((Number) op.get("button")).intValue());
                JSONArray out = new JSONArray();
                out.add(dialogue.stage);
                out.add(PLAYER.getDialogueInterpreter().activeTopics.size());
                return out;
            }
            case "pulse":
                // The submitted pulse's body (Pulse.update's delay and node checks are the core's).
                if (op.get("player") != null) W.state.put("player", op.get("player"));
                return W.pulses.get(((Number) op.get("index")).intValue()).pulse();
            case "clear":
                W.npcs.get(((Number) op.get("index")).intValue()).clear();
                return null;
            case "deactivate":
                W.npcs.get(((Number) op.get("index")).intValue()).active = false;
                return null;
            default:
                throw new IllegalArgumentException(kind);
        }
    }
}
