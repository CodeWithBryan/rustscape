package oracle;

import content.global.handlers.item.withitem.GraniteSplittingPlugin;
import content.global.handlers.item.withobject.AmmoMouldOnFurnace;
import core.game.node.scenery.Scenery;
import core.game.world.map.Location;
import content.global.skill.smithing.DragonShieldDialogue;
import content.region.asgarnia.trollheim.handlers.gwd.GodswordDialogue;
import core.game.dialogue.DialoguePlugin;
import content.global.skill.gather.PickaxeRepairPlugin;
import core.game.interaction.NodeUsageEvent;
import core.game.interaction.UseWithHandler;
import core.game.node.entity.player.Player;
import core.game.node.item.Item;
import java.io.BufferedReader;
import java.io.InputStreamReader;
import java.io.PrintStream;
import java.nio.charset.StandardCharsets;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;
import org.json.simple.parser.JSONParser;

/** Drives the unmodified skill-side item handlers over the recording world, one JSON case per line. */
public final class Oracle {
    private static final Player PLAYER = new Player();
    private static final java.util.Map<String, UseWithHandler> PLUGINS = new java.util.LinkedHashMap<>();
    private static final JSONArray REGISTERED = new JSONArray();
    private static final java.util.Map<String, DialoguePlugin> DIALOGUES = new java.util.LinkedHashMap<>();
    /** The dialogue the case opened last. */
    private static DialoguePlugin dialogue;
    private static final content.global.handlers.item.GodswordDismantlePlugin DISMANTLE =
        new content.global.handlers.item.GodswordDismantlePlugin();
    private static final content.region.morytania.phas.handlers.TokenCollectOption TOKEN =
        new content.region.morytania.phas.handlers.TokenCollectOption();

    @SuppressWarnings("unchecked")
    public static void main(String[] args) throws Throwable {
        JSONParser parser = new JSONParser();
        PLUGINS.put("pickaxe", new PickaxeRepairPlugin());
        PLUGINS.put("granite", new GraniteSplittingPlugin());
        PLUGINS.put("hilt", new content.global.handlers.item.withitem.GodswordHiltAttachPlugin());
        PLUGINS.put("firelighter", new content.global.handlers.item.withitem.FirelighterPlugin());
        PLUGINS.put("lava", new content.global.handlers.item.withitem.LavaScalePlugin());
        PLUGINS.put("impjar", new content.global.handlers.item.withitem.ImpJarCreatePlugin());
        for (java.util.Map.Entry<String, UseWithHandler> e : PLUGINS.entrySet()) {
            W.trace = new JSONArray();
            Object instance = e.getValue().newInstance(null);
            JSONArray row = new JSONArray();
            row.add(e.getKey());
            row.add(instance == e.getValue());
            row.add(ints(e.getValue().allowedNodes));
            row.add(W.trace);
            REGISTERED.add(row);
        }
        {
            // LavaScalePlugin.newInstance's ClassScanner.definePlugin(new AntifireMakePlugin()).
            UseWithHandler antifire = (UseWithHandler) W.defined.get(0);
            PLUGINS.put("antifire", antifire);
            JSONArray row = new JSONArray();
            row.add("antifire");
            row.add(ints(antifire.allowedNodes));
            REGISTERED.add(row);
        }
        DIALOGUES.put("shield", new DragonShieldDialogue());
        DIALOGUES.put("godsword", new GodswordDialogue());
        DIALOGUES.put("ghost", new content.region.morytania.phas.dialogue.GhostDiscipleDialogue());
        for (java.util.Map.Entry<String, DialoguePlugin> e : DIALOGUES.entrySet()) {
            JSONArray row = new JSONArray();
            row.add(e.getKey());
            row.add(ints(e.getValue().getIds()));
            REGISTERED.add(row);
        }
        {
            // TokenCollectOption.newInstance(null): its handler put on the NPC definition.
            W.trace = new JSONArray();
            Object instance = TOKEN.newInstance(null);
            JSONArray row = new JSONArray();
            row.add("token");
            row.add(instance == TOKEN);
            row.add(W.trace);
            REGISTERED.add(row);
        }
        // DialogueInterpreter.open(key, args): PLUGINS.get(key), newInstance(player), open(args); a false open drops it.
        W.opener = (key, given) -> {
            DialoguePlugin found = null;
            for (DialoguePlugin d : DIALOGUES.values()) for (int id : d.getIds()) if (id == key) found = d;
            if (found == null) return false;
            dialogue = found.newInstance(PLAYER);
            if (!dialogue.open(given)) {
                dialogue = null;
                return false;
            }
            return true;
        };
        {
            // GodswordDismantlePlugin.newInstance(null): its handler put on the four godswords.
            W.trace = new JSONArray();
            Object instance = DISMANTLE.newInstance(null);
            JSONArray row = new JSONArray();
            row.add("dismantle");
            row.add(instance == DISMANTLE);
            row.add(W.trace);
            REGISTERED.add(row);
        }
        new AmmoMouldOnFurnace().defineListeners();
        new content.global.skill.smithing.BarbSpearListener().defineListeners();
        new content.region.morytania.phas.handlers.BoneGrinderListener().defineListeners();
        new content.global.handlers.item.withobject.SpiritShieldBlessListener().defineListeners();
        new content.global.handlers.item.withitem.CalquatKeg().defineListeners();
        new content.global.handlers.item.withitem.WatermelonOnSack().defineListeners();
        new content.global.handlers.item.withitem.HaySackOnSpear().defineListeners();
        new content.global.handlers.item.withitem.OilFishingRodListener().defineListeners();
        new content.global.handlers.item.withitem.PoisonedWeaponListeners().defineListeners();
        new content.global.handlers.item.withitem.FruitCuttingListener().defineListeners();
        new content.global.handlers.item.BoltPouchListener().defineListeners();
        new content.global.handlers.iface.BoltPouchInterface().defineInterfaceListeners();
        {
            // FurClothingInterface: ClassScanner's PLUGIN branch, newInstance(null) (ComponentDefinition.put).
            W.trace = new JSONArray();
            content.global.handlers.iface.FurClothingInterface fur = new content.global.handlers.iface.FurClothingInterface();
            Object instance = fur.newInstance(null);
            JSONArray row = new JSONArray();
            row.add("component");
            row.add(instance == fur);
            row.add(W.trace);
            REGISTERED.add(row);
        }
        {
            JSONArray row = new JSONArray();
            row.add("iface");
            row.add(new JSONArray() {{ addAll(new java.util.TreeSet<>(W.ifaceOn.keySet())); }});
            row.add(new JSONArray() {{ addAll(new java.util.TreeSet<>(W.ifaceOpen.keySet())); }});
            REGISTERED.add(row);
        }
        for (W.OnRegistration r : W.ons) {
            JSONArray row = new JSONArray();
            row.add("on");
            row.add(r.type);
            row.add(r.id);
            JSONArray options = new JSONArray();
            for (String o : r.options) options.add(o);
            row.add(options);
            REGISTERED.add(row);
        }
        {
            W.trace = new JSONArray();
            content.region.morytania.phas.handlers.EctoplasmFillPlugin fill = new content.region.morytania.phas.handlers.EctoplasmFillPlugin();
            PLUGINS.put("ectoplasm", fill);
            Object instance = fill.newInstance(null);
            JSONArray row = new JSONArray();
            row.add("ectoplasm");
            row.add(instance == fill);
            row.add(ints(fill.allowedNodes));
            row.add(W.trace);
            REGISTERED.add(row);
        }
        for (W.Registration r : W.registrations) {
            JSONArray row = new JSONArray();
            row.add("onUseWith");
            row.add(r.type);
            row.add(ints(r.used));
            row.add(ints(r.with));
            REGISTERED.add(row);
        }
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
    private static JSONArray run(JSONObject c) throws Exception {
        W.state = (JSONObject) new JSONParser().parse(((JSONObject) c.get("state")).toJSONString());
        dialogue = null;
        W.handler = null;
        W.pulse = null;
        W.pulses.clear();
        W.action = null;
        W.file = null;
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

    private static Item slotted(JSONArray a) {
        if (a == null) return null;
        Item item = new Item(((Number) a.get(0)).intValue(), ((Number) a.get(1)).intValue());
        int slot = ((Number) a.get(2)).intValue();
        item.setSlot(slot);
        if (slot >= 0 && slot < 28) {
            Integer id = W.slotId(slot);
            if (id != null && id == item.getId()) W.eventAt.put(slot, item);
        }
        return item;
    }

    private static String failure(RuntimeException e) {
        if (e instanceof NullPointerException) return "Null";
        if (e instanceof ClassCastException) return "Cast";
        return e.getClass().getName();
    }

    private static int number(JSONObject op, String key) { return ((Number) op.get(key)).intValue(); }

    @SuppressWarnings("unchecked")
    private static JSONArray ints(int[] values) {
        JSONArray row = new JSONArray();
        for (int v : values) row.add(v);
        return row;
    }

    /** An [id, amount, slot] item. */
    private static Item item3(JSONArray a) {
        Item item = new Item(((Number) a.get(0)).intValue(), ((Number) a.get(1)).intValue());
        item.setSlot(((Number) a.get(2)).intValue());
        return item;
    }

    @SuppressWarnings("unchecked")
    private static Object step(JSONObject op) throws Exception {
        String kind = (String) op.get("op");
        switch (kind) {
            case "registrations":
                return REGISTERED;
            case "handle": {
                // UseWithHandler.handle of the named plugin with an event of two items, not UseWithHandler.run.
                UseWithHandler plugin = PLUGINS.get((String) op.get("plugin"));
                Item used = new Item(number(op, "used"), op.containsKey("amount") ? number(op, "amount") : 1);
                return plugin.handle(new NodeUsageEvent(PLAYER, 0, used, new Item(number(op, "with"))));
            }
            case "open": {
                // DialogueInterpreter.open(key, args): newInstance(player), then open(args...) (each argument an Integer).
                dialogue = DIALOGUES.get((String) op.get("dialogue")).newInstance(PLAYER);
                JSONArray given = (JSONArray) op.get("args");
                Object[] args = new Object[given.size()];
                for (int i = 0; i < args.length; i++) {
                    Object a = given.get(i);
                    // "npc" is the ghost disciple, a boolean a Boolean, a number an Integer.
                    args[i] = a == null ? null : "npc".equals(a) ? new core.game.node.entity.npc.NPC()
                        : a instanceof Boolean ? a : (Object) ((Number) a).intValue();
                }
                boolean opened = dialogue.open(args);
                JSONArray row = new JSONArray();
                row.add(opened);
                row.add(dialogue.getStage());
                return row;
            }
            case "use": {
                // InteractionListeners' use-with lookup with a scenery: the used id among a registration's used ids and the
                // scenery's among its with ids; the handler invoked with the player, the item and the scenery.
                int used = number(op, "used");
                JSONArray at = (JSONArray) op.get("scenery");
                int id = ((Number) at.get(0)).intValue();
                Scenery with = new Scenery(id, new Location(((Number) at.get(1)).intValue(), ((Number) at.get(2)).intValue(), ((Number) at.get(3)).intValue()));
                for (W.Registration r : W.registrations) {
                    boolean u = false, w = false;
                    for (int i : r.used) u |= i == used;
                    for (int i : r.with) w |= i == id;
                    if (u && w) return r.use.invoke(PLAYER, new Item(used), with);
                }
                return "unhandled";
            }
            case "useItem": {
                // InteractionListeners.run with two items: get(used, with), else flipped (an item's amount second).
                JSONArray a = (JSONArray) op.get("used"), b = (JSONArray) op.get("with");
                Item ua = new Item(((Number) a.get(0)).intValue(), a.size() > 1 ? ((Number) a.get(1)).intValue() : 1);
                Item ub = new Item(((Number) b.get(0)).intValue(), b.size() > 1 ? ((Number) b.get(1)).intValue() : 1);
                Item[][] orders = { { ua, ub }, { ub, ua } };
                for (Item[] pair : orders) {
                    for (W.Registration r : W.registrations) {
                        if (!r.type.equals("ITEM")) continue;
                        boolean u = false, w = false;
                        for (int i : r.used) u |= i == pair[0].getId();
                        for (int i : r.with) w |= i == pair[1].getId();
                        if (u && w) return r.use.invoke(PLAYER, pair[0], pair[1]);
                    }
                }
                return "unhandled";
            }
            case "slotted": {
                // UseWithHandler.handle of the named plugin with two slotted items ([id, amount, slot]; used may be null);
                // an item whose slot holds its id is that slot's object.
                W.eventAt.clear();
                Item used = slotted((JSONArray) op.get("used"));
                Item base = slotted((JSONArray) op.get("with"));
                return PLUGINS.get((String) op.get("plugin")).handle(new NodeUsageEvent(PLAYER, 0, used, base));
            }
            case "impjar": {
                // ImpJarCreatePlugin.handle with a slotted used item ([id, amount, slot]) and a slotted item or "scenery"
                // (the still 5909).
                Item used = item3((JSONArray) op.get("used"));
                Object w = op.get("with");
                core.game.node.Node with = "scenery".equals(w) ? new Scenery(5909, new Location(0, 0, 0)) : item3((JSONArray) w);
                return PLUGINS.get("impjar").handle(new NodeUsageEvent(PLAYER, 0, used, with));
            }
            case "dismantle": {
                W.eventAt.clear();
                Item item = slotted((JSONArray) op.get("item"));
                return DISMANTLE.handle(PLAYER, item, (String) op.get("option"));
            }
            case "create":
                if (W.handler == null) return "no handler";
                W.handler.create(number(op, "amount"), number(op, "index"));
                return null;
            case "getAll":
                if (W.handler == null) return "no handler";
                return W.handler.getAll(number(op, "index"));
            case "pulse": {
                // One tick of the submitted pulse (or of the case's `index`th pulse run or submitted): its pulse()
                // answer, running flag and delay.
                core.game.system.task.Pulse p = W.pulse;
                if (op.containsKey("index")) {
                    int i = number(op, "index");
                    p = i < W.pulses.size() ? W.pulses.get(i) : null;
                }
                if (p == null) return "no pulse";
                boolean done = p.pulse();
                JSONArray row = new JSONArray();
                row.add(done);
                row.add(p.isRunning());
                if (op.containsKey("index")) row.add(p.getDelay());
                return row;
            }
            case "on": {
                // InteractionListeners' option lookup: the registration of the scenery id with the option, its lambda.
                int id = number(op, "id");
                String option = (String) op.get("option");
                for (W.OnRegistration r : W.ons) {
                    if (r.id != id) continue;
                    for (String o : r.options) {
                        if (o.equals(option)) return r.handler.invoke(PLAYER, new Scenery(id, new Location(0, 0, 0)));
                    }
                }
                return "unhandled";
            }
            case "action":
                // A click on the options the case opened: the dialogue action added last.
                if (W.action == null) return "no action";
                W.action.handle(PLAYER, number(op, "button"));
                return null;
            case "option": {
                // TokenCollectOption.handle(player, the disciple, option), then the stage of the dialogue it opened.
                boolean handled = TOKEN.handle(PLAYER, new core.game.node.entity.npc.NPC(), (String) op.get("option"));
                JSONArray row = new JSONArray();
                row.add(handled);
                row.add(dialogue == null ? null : (Object) dialogue.getStage());
                return row;
            }
            case "worship":
                new Worship().run(PLAYER);
                return null;
            case "stop": {
                // The pulse manager's stop of the submitted pulse: its running flag after.
                if (W.pulse == null) return "no pulse";
                W.pulse.stop();
                return W.pulse.isRunning();
            }
            case "name": {
                // The skill dialogue's getName of an item.
                if (W.handler == null) return "no handler";
                return W.handler.name(new Item(number(op, "item")));
            }
            case "set":
                W.state.putAll((JSONObject) new JSONParser().parse(((JSONObject) op.get("state")).toJSONString()));
                return null;
            case "itemOn": {
                // InteractionListeners' option lookup on an item: the ITEM registration of the id with the option, its
                // lambda with the item ([id, amount]).
                int id = number(op, "id");
                String option = (String) op.get("option");
                JSONArray a = (JSONArray) op.get("item");
                Item item = new Item(((Number) a.get(0)).intValue(), ((Number) a.get(1)).intValue());
                for (W.OnRegistration r : W.ons) {
                    if (r.id != id || !r.type.equals("ITEM")) continue;
                    for (String o : r.options) if (o.equals(option)) return r.handler.invoke(PLAYER, item);
                }
                return "unhandled";
            }
            case "ifaceOpen": {
                // InterfaceListeners' onOpen of the interface.
                int iface = number(op, "iface");
                if (!W.ifaceOpen.containsKey(iface)) return "unhandled";
                return W.ifaceOpen.get(iface).invoke(PLAYER, new core.game.component.Component(iface));
            }
            case "ifaceButton": {
                // InterfaceListeners' on(interface): its handler with the opcode, button and slot (item -1).
                int iface = number(op, "iface");
                if (!W.ifaceOn.containsKey(iface)) return "unhandled";
                return W.ifaceOn.get(iface).invoke(PLAYER, new core.game.component.Component(iface), number(op, "opcode"),
                    number(op, "button"), number(op, "slot"), -1);
            }
            case "componentOpen": {
                // Component.open's plugin.open(player, component) of the interface's ComponentDefinition plugin.
                int iface = number(op, "iface");
                if (!W.componentPlugins.containsKey(iface)) return "unhandled";
                W.componentPlugins.get(iface).open(PLAYER, new core.game.component.Component(iface));
                return null;
            }
            case "componentHandle": {
                // The interface's ComponentDefinition plugin's handle(player, component, opcode, button, slot, itemId).
                int iface = number(op, "iface");
                if (!W.componentPlugins.containsKey(iface)) return "unhandled";
                return W.componentPlugins.get(iface).handle(PLAYER, new core.game.component.Component(iface),
                    number(op, "opcode"), number(op, "button"), number(op, "slot"), number(op, "item"));
            }
            case "fileNext": {
                // The interpreter's handle(component, button) of the DialogueFile opened last: its handle, then its stage.
                if (W.file == null) return "no file";
                W.file.handle(number(op, "iface"), number(op, "button"));
                return W.file.getStage();
            }
            case "next": {
                // The Continue packet: handle(interfaceId, buttonId) of the open dialogue.
                if (dialogue == null) return "no dialogue";
                boolean handled = dialogue.handle(number(op, "iface"), number(op, "button"));
                JSONArray row = new JSONArray();
                row.add(handled);
                row.add(dialogue.getStage());
                return row;
            }
            default:
                throw new IllegalArgumentException(kind);
        }
    }
}
