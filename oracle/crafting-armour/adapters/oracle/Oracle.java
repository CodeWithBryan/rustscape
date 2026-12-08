package oracle;

import content.global.skill.crafting.SnakeSkinPlugin;
import content.global.skill.crafting.StitchCraftPlugin;
import content.global.skill.crafting.StuddedArmourPlugin;
import content.global.skill.crafting.StuddedArmourPlugin.StuddedArmour;
import content.global.skill.crafting.armour.LeatherCrafting;
import content.global.skill.crafting.armour.SnakeSkin;
import content.global.handlers.iface.TanningInterface;
import content.global.skill.crafting.TanningProduct;
import content.region.fremennik.neitiznot.handlers.YakArmourPlugin;
import core.game.component.Component;
import core.game.dialogue.SkillDialogueHandler;
import core.game.interaction.NodeUsageEvent;
import core.game.interaction.UseWithHandler;
import core.game.node.item.Item;
import java.io.BufferedReader;
import java.io.InputStreamReader;
import java.io.PrintStream;
import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.nio.charset.StandardCharsets;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;
import org.json.simple.parser.JSONParser;

/** Drives the unmodified studded armour, snakeskin and stitch crafting sources over the recording world, one JSON case per line. */
public final class Oracle {
    private static StuddedArmourPlugin studded;
    private static SnakeSkinPlugin skin;
    private static StitchCraftPlugin stitch;
    private static YakArmourPlugin yak;
    /** YakArmourPlugin's addHandler calls, kept apart so the first case's registrations row is unchanged. */
    private static final java.util.List<W.Handler> yakHandlers = new java.util.ArrayList<>();

    public static void main(String[] args) throws Throwable {
        JSONParser parser = new JSONParser();
        studded = new StuddedArmourPlugin();
        studded.newInstance(null);
        skin = new SnakeSkinPlugin();
        skin.newInstance(null);
        stitch = new StitchCraftPlugin();
        stitch.newInstance(null);
        int before = W.handlers.size();
        yak = new YakArmourPlugin();
        yak.newInstance(null);
        while (W.handlers.size() > before) yakHandlers.add(W.handlers.remove(before));
        new TanningInterface().defineInterfaceListeners();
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
        W.pulse = null;
        W.handler = null;
        W.input = null;
        W.player.attributes.clear();
        Object charges = W.state.get("charges");
        if (charges != null) W.player.attributes.store("threadCharges", ((Number) charges).intValue());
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
        if (e instanceof ClassCastException) return "Cast";
        if (e instanceof IndexOutOfBoundsException) return "Index";
        return e.getClass().getName();
    }

    private static int number(JSONObject op, String key) { return ((Number) op.get(key)).intValue(); }

    private static Item item(JSONObject op, String key) {
        Object id = op.get(key);
        return id == null ? null : new Item(((Number) id).intValue());
    }

    @SuppressWarnings("unchecked")
    private static JSONArray ints(int[] values) {
        JSONArray row = new JSONArray();
        for (int v : values) row.add(v);
        return row;
    }

    private static UseWithHandler plugin(String name) {
        switch (name) {
            case "studs": return studded;
            case "skin": return skin;
            case "yak": return yak;
            default: return stitch;
        }
    }

    @SuppressWarnings("unchecked")
    private static Object step(JSONObject op) throws Exception {
        String kind = (String) op.get("op");
        switch (kind) {
            case "registrations": {
                JSONArray all = new JSONArray();
                for (UseWithHandler p : new UseWithHandler[] {studded, skin, stitch})
                    all.add(W.list("allowed", p.getClass().getName(), ints(p.allowedNodes)));
                for (W.Handler h : W.handlers)
                    all.add(W.list("addHandler", h.handler.getClass().getName(), h.id, h.type));
                return all;
            }
            case "tables": {
                JSONArray rows = new JSONArray();
                for (StuddedArmour s : StuddedArmour.values())
                    rows.add(W.list(s.name(), s.getItem().getId(), s.getItem().getAmount(), s.getStudded().getId(),
                                    s.getStudded().getAmount(), s.getLevel(), W.bits(s.getExperience()),
                                    StuddedArmour.forItem(s.getItem()).name()));
                for (SnakeSkin s : SnakeSkin.values())
                    rows.add(W.list(s.name(), s.getProduct().getId(), s.getProduct().getAmount(), s.getLevel(),
                                    W.bits(s.getExperience()), s.getRequiredAmount()));
                Item[] skins = skin.getSkins();
                JSONArray ids = new JSONArray();
                for (Item i : skins) ids.add(i.getId());
                rows.add(ids);
                rows.add(W.list(StuddedArmour.forItem(new Item(2370)) == null, LeatherCrafting.NEEDLE,
                                LeatherCrafting.THREAD.getId(), LeatherCrafting.THREAD.getAmount()));
                return rows;
            }
            case "names": {
                JSONArray rows = new JSONArray();
                for (String[] row : core.cache.def.impl.ItemDefinition.NAMES) rows.add(W.list(Integer.parseInt(row[0]), row[1]));
                return rows;
            }
            case "yak_registrations": {
                JSONArray all = new JSONArray();
                all.add(W.list("allowed", yak.getClass().getName(), ints(yak.allowedNodes)));
                for (W.Handler h : yakHandlers) all.add(W.list("addHandler", h.handler.getClass().getName(), h.id, h.type));
                all.add(W.list("interface", W.ifaceId));
                return all;
            }
            case "tan_tables": {
                JSONArray rows = new JSONArray();
                for (TanningProduct t : TanningProduct.values())
                    rows.add(W.list(t.name(), t.getButton(), t.getItem(), t.getProduct()));
                JSONArray ids = new JSONArray();
                for (int id = -1; id < 11; id++) {
                    TanningProduct t = TanningProduct.forId(id);
                    ids.add(t == null ? null : t.name());
                }
                rows.add(ids);
                JSONArray items = new JSONArray();
                for (int id : new int[] {1739, 6287, 7801, 1753, 1751, 1749, 1747, 6289, 0}) {
                    TanningProduct t = TanningProduct.forItemId(id);
                    items.add(t == null ? null : t.name());
                }
                rows.add(items);
                return rows;
            }
            case "names2": {
                JSONArray rows = new JSONArray();
                for (String[] row : core.cache.def.impl.ItemDefinition.NAMES2) rows.add(W.list(Integer.parseInt(row[0]), row[1]));
                return rows;
            }
            case "tan": {
                // TanningProduct.tan(player, amount, forId(button)).
                TanningProduct.tan(W.player, number(op, "amount"), TanningProduct.forId(number(op, "button")));
                return null;
            }
            case "tan_open":
                TanningProduct.open(W.player, number(op, "npc"));
                return null;
            case "iface": {
                // TanningInterface's on(324) handler, as the listener registry would invoke it.
                @SuppressWarnings("unchecked")
                kotlin.jvm.functions.Function6<Object, Object, Object, Object, Object, Object, Boolean> f =
                    (kotlin.jvm.functions.Function6<Object, Object, Object, Object, Object, Object, Boolean>) W.iface;
                return f.invoke(W.player, new Component(324), number(op, "opcode"), number(op, "button"), 0, -1);
            }
            case "input": {
                // The kept sendInputDialogue handler with the value (a number as an Int, anything else as given).
                if (W.input == null) return "no input";
                @SuppressWarnings("unchecked")
                kotlin.jvm.functions.Function1<Object, Object> f = (kotlin.jvm.functions.Function1<Object, Object>) W.input;
                Object value = op.get("value");
                f.invoke(value instanceof Number ? (Object) Integer.valueOf(((Number) value).intValue()) : value);
                return null;
            }
            case "set":
                W.state.putAll((JSONObject) new JSONParser().parse(((JSONObject) op.get("state")).toJSONString()));
                return null;
            case "handle":
                // The plugin's handle with an event of the items named (or null), not UseWithHandler.run.
                return plugin((String) op.get("plugin")).handle(new NodeUsageEvent(W.player, 0, item(op, "used"), item(op, "with")));
            case "create":
                if (W.handler == null) return "no handler";
                W.handler.create(number(op, "amount"), number(op, "index"));
                return null;
            case "all":
                if (W.handler == null) return "no handler";
                return W.handler.getAll(number(op, "index"));
            case "label": {
                // getName(item) of the last handler, a protected method, by reflection.
                if (W.handler == null) return "no handler";
                Method m = SkillDialogueHandler.class.getDeclaredMethod("getName", Item.class);
                m.setAccessible(true);
                try {
                    return m.invoke(W.handler, item(op, "item"));
                } catch (InvocationTargetException e) {
                    throw (RuntimeException) e.getCause();
                }
            }
            case "decay":
                LeatherCrafting.decayThread(W.player);
                return null;
            case "pulse": {
                // pulse() of the pulse the last run kept: its answer, its delay and whether it is running.
                if (W.pulse == null) return "no pulse";
                boolean done = W.pulse.pulse();
                return W.list(done, W.pulse.getDelay(), W.pulse.isRunning());
            }
            case "stop": {
                if (W.pulse == null) return "no pulse";
                W.pulse.stop();
                return W.pulse.isRunning();
            }
            default:
                throw new IllegalArgumentException(kind);
        }
    }
}
