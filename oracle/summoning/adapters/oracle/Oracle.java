package oracle;

import content.global.skill.summoning.ObeliskOptionPlugin;
import content.global.skill.summoning.SummoningCreationPlugin;
import content.global.skill.summoning.SummoningPouch;
import content.global.skill.summoning.SummoningScroll;
import content.global.skill.summoning.SummoningTrainingRoom;
import content.global.skill.summoning.familiar.BurdenInterfacePlugin;
import content.global.skill.summoning.pet.IncubatorEgg;
import content.global.skill.summoning.pet.IncubatorHandler;
import content.global.skill.summoning.pet.IncubatorTimer;
import core.game.component.Component;
import core.game.interaction.NodeUsageEvent;
import core.game.node.item.Item;
import core.game.node.scenery.Scenery;
import core.game.world.map.Location;
import java.io.BufferedReader;
import java.io.InputStreamReader;
import java.io.PrintStream;
import java.nio.charset.StandardCharsets;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;
import org.json.simple.parser.JSONParser;

/** Drives the unmodified summoning creation sources over the recording world, one JSON case per line. */
public final class Oracle {
    private static SummoningCreationPlugin creation;
    private static ObeliskOptionPlugin obelisk;
    private static BurdenInterfacePlugin burden;
    private static SummoningTrainingRoom room;

    public static void main(String[] args) throws Throwable {
        JSONParser parser = new JSONParser();
        W.trace = new JSONArray();
        creation = new SummoningCreationPlugin();
        creation.newInstance(null);
        obelisk = new ObeliskOptionPlugin();
        obelisk.newInstance(null);
        burden = new BurdenInterfacePlugin();
        burden.newInstance(null);
        room = new SummoningTrainingRoom();
        room.newInstance(null);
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
        W.input = null;
        W.timer = null;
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
        return e.getClass().getName();
    }

    private static int number(JSONObject op, String key) { return ((Number) op.get(key)).intValue(); }

    @SuppressWarnings("unchecked")
    private static JSONArray ints(int[] values) {
        JSONArray row = new JSONArray();
        for (int v : values) row.add(v);
        return row;
    }

    private static Object name(Enum<?> e) { return e == null ? null : e.name(); }

    @SuppressWarnings("unchecked")
    private static Object step(JSONObject op) throws Exception {
        String kind = (String) op.get("op");
        switch (kind) {
            case "registrations": {
                JSONArray all = new JSONArray();
                for (String d : W.defined) all.add(W.list("defined", d));
                for (W.Handler h : W.handlers)
                    all.add(W.list("addHandler", h.handler.getClass().getName(), h.id, h.type, ints(h.handler.allowedNodes)));
                for (W.Plugin p : W.plugins)
                    all.add(W.list("component", p.id, p.plugin.getClass().getName()));
                for (W.Option o : W.options)
                    all.add(W.list("option", o.name, o.handler.getClass().getName()));
                return all;
            }
            case "tables": {
                JSONArray pouches = new JSONArray();
                for (SummoningPouch p : SummoningPouch.values())
                    pouches.add(W.list(p.name(), p.getSlot(), p.getPouchId(), p.getLevelRequired(), W.bits(p.getCreateExperience()), W.items(p.getItems())));
                JSONArray scrolls = new JSONArray();
                for (SummoningScroll s : SummoningScroll.values())
                    scrolls.add(W.list(s.name(), s.getSlotId(), s.getItemId(), W.bits(s.getExperience()), s.getLevel(), ints(s.getItems())));
                JSONArray lookups = new JSONArray();
                for (int i = -2; i <= 80; i++)
                    lookups.add(W.list(i, name(SummoningPouch.forSlot(i)), name(SummoningScroll.forId(i))));
                JSONArray forPouch = new JSONArray();
                for (int id : new int[] {-1, 0, 12047, 12043, 12019, 12007, 12790, 12776, 12155})
                    forPouch.add(W.list(id, name(SummoningScroll.forPouch(id))));
                for (SummoningPouch p : SummoningPouch.values())
                    forPouch.add(W.list(p.getPouchId(), name(SummoningScroll.forPouch(p.getPouchId()))));
                return W.list(pouches, scrolls, lookups, forPouch);
            }
            case "set":
                W.state.putAll((JSONObject) new JSONParser().parse(((JSONObject) op.get("state")).toJSONString()));
                return null;
            case "button":
                return creation.handle(W.player, new Component(number(op, "component")), number(op, "opcode"), number(op, "button"),
                                       number(op, "slot"), 0);
            case "burden":
                return burden.handle(W.player, new Component(number(op, "component")), number(op, "opcode"), number(op, "button"),
                                     number(op, "slot"), 0);
            case "option":
                return obelisk.handle(W.player, new Scenery(number(op, "id"), new Location(2209, 5344, 0)), (String) op.get("option"));
            case "room":
                // SummoningTrainingRoom.handle with the scenery and option the case names.
                return room.handle(W.player, new Scenery(number(op, "id"), Location.create(number(op, "x"), number(op, "y"), number(op, "z"))),
                                   (String) op.get("option"));
            case "use": {
                // ObeliskHandler.handle with a pouch used on an obelisk, not UseWithHandler.run.
                W.Handler h = W.handlers.get(0);
                return h.handler.handle(new NodeUsageEvent(W.player, 0, new Item(number(op, "used")),
                                                           new Scenery(number(op, "with"), new Location(0, 0, 0))));
            }
            case "input": {
                if (W.input == null) return "no input";
                Object value = op.get("value");
                W.input.invoke(value instanceof Number ? (Object) ((Number) value).intValue() : value);
                return null;
            }
            case "petRegister": {
                // FamiliarFeedPlugin() and FamiliarItemOptionPlugin's newInstance, made here so the registrations case
                // is unchanged; the handlers they add are taken back out of the case's world.
                int before = W.handlers.size();
                content.global.skill.summoning.familiar.FamiliarFeedPlugin feed = new content.global.skill.summoning.familiar.FamiliarFeedPlugin();
                try {
                    feed.newInstance(null);
                    new content.global.skill.summoning.familiar.FamiliarItemOptionPlugin().newInstance(null);
                } catch (RuntimeException e) {
                    while (W.handlers.size() > before) W.handlers.remove(before);
                    throw e;
                } catch (Throwable e) {
                    throw new IllegalStateException(e);
                }
                JSONArray added = new JSONArray();
                while (W.handlers.size() > before) {
                    W.Handler h = W.handlers.remove(before);
                    added.add(W.list(h.id, h.type, h.handler == feed));
                }
                return W.list(ints(feed.allowedNodes), added);
            }
            case "feed": {
                Object with = op.get("with");
                core.game.node.Node node = "pet".equals(with) ? new content.global.skill.summoning.pet.Pet()
                    : "familiar".equals(with) ? new content.global.skill.summoning.familiar.Familiar()
                    : new core.game.node.entity.npc.NPC();
                return new content.global.skill.summoning.familiar.FamiliarFeedPlugin().handle(
                    new NodeUsageEvent(W.player, 0, new Item(number(op, "food")), node));
            }
            case "petOption":
                return new content.global.skill.summoning.familiar.FamiliarItemOptionPlugin().handle(
                    W.player, new Item(number(op, "id"), number(op, "amount")), (String) op.get("option"));
            case "pulse": {
                if (W.pulse == null) return "no pulse";
                boolean done = W.pulse.pulse();
                return W.list(done, W.pulse.getDelay(), W.pulse.isRunning());
            }
            case "stop": {
                if (W.pulse == null) return "no pulse";
                W.pulse.stop();
                return W.pulse.isRunning();
            }
            case "incRegister":
                new IncubatorHandler().defineListeners();
                return null;
            case "incTables": {
                JSONArray eggs = new JSONArray();
                for (IncubatorEgg e : IncubatorEgg.values())
                    eggs.add(W.list(e.name(), e.ordinal(), e.getEgg().getId(), e.getEgg().getAmount(), e.getLevel(), e.getInucbationTime(),
                                    e.getProduct().getId(), e.getProduct().getAmount()));
                JSONArray lookups = new JSONArray();
                for (Object id : (JSONArray) op.get("ids")) {
                    IncubatorEgg e = IncubatorEgg.forItem(new Item(((Number) id).intValue()));
                    lookups.add(W.list(id, name(e)));
                }
                IncubatorHandler h = new IncubatorHandler();
                IncubatorTimer t = new IncubatorTimer();
                return W.list(eggs, lookups, ints(h.getEggIds()), ints(h.getIncubators()), t.getIdentifier(), t.getRunInterval(),
                              t.getInitialRunDelay(), t.isSoft(), t.isAuto(), t.getFlags().length);
            }
            case "incUse":
                return W.useWith.invoke(W.player, new Item(number(op, "egg"), number(op, "amount")),
                                        new Scenery(number(op, "with"), new Location(0, 0, 0)));
            case "incOption":
                return W.listeners.get((String) op.get("option")).invoke(W.player, new Scenery(number(op, "id"), new Location(0, 0, 0)));
            case "incParse": {
                IncubatorTimer t = new IncubatorTimer();
                W.timer = t;
                t.parse((JSONObject) op.get("root"), W.player);
                return null;
            }
            case "incSave": {
                if (W.timer == null) return "no timer";
                JSONObject root = new JSONObject();
                ((IncubatorTimer) W.timer).save(root, W.player);
                return root;
            }
            case "incOnRegister":
                if (W.timer == null) return "no timer";
                W.timer.onRegister(Boolean.TRUE.equals(op.get("npc")) ? new core.game.node.entity.npc.NPC() : W.player);
                return null;
            case "incRun":
                if (W.timer == null) return "no timer";
                return W.timer.run(Boolean.TRUE.equals(op.get("npc")) ? new core.game.node.entity.npc.NPC() : W.player);
            case "incClear":
                W.timer = null;
                return null;
            case "incEgg": {
                IncubatorTimer.IncubatingEgg e = IncubatorTimer.Companion.getEggFor(W.player, number(op, "region"));
                return e == null ? null : W.list(e.getRegion(), e.getEgg().name(), e.getEndTime(), e.getFinished());
            }
            case "incRegisterEgg":
                IncubatorTimer.Companion.registerEgg(W.player, number(op, "region"), IncubatorEgg.values()[number(op, "egg")]);
                return null;
            case "incRemoveEgg":
                return name(IncubatorTimer.Companion.removeEgg(W.player, number(op, "region")));
            case "incVarbit":
                return IncubatorTimer.Companion.varbitForRegion(number(op, "region"));
            default:
                throw new IllegalArgumentException(kind);
        }
    }
}
