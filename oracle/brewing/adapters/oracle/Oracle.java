package oracle;

import content.global.skill.cooking.fermenting.AppleMushListener;
import content.global.skill.cooking.fermenting.BrewGrowth;
import content.global.skill.cooking.fermenting.BrewingListener;
import content.global.skill.cooking.fermenting.CalquatDecant;
import content.global.skill.cooking.fermenting.KeldaStoutGrowth;
import content.global.skill.cooking.fermenting.Vat;
import core.game.node.entity.player.Player;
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

/**
 * Drives the unmodified brewing classes over the recording world, one JSON case per line. Operations: `define`
 * (BrewingListener's or AppleMushListener's no-argument constructor, then defineListeners), `use` (the handler kept
 * under the used item, the scenery and SCENERY, invoked with the player, an Item of the used id and a Scenery of the
 * id at the case's location; "none" when nothing is registered), `interact` (the `on` handler under the id, SCENERY
 * and the option lowercased), `script` (the index-th queued script invoked with the stage), `run` (the BrewGrowth
 * timer's run; "none" without one), `kelda` (the index-th KeldaStoutGrowth's run), `save` (BrewGrowth.save into a new
 * JSONObject, answered as its text), `login` (a new BrewGrowth parses the given JSON, then registerTimer), `state`
 * (each vat of BrewGrowth.getVats(): stage, The Stuff, next brew and item), `brew` (the ::brew command's body:
 * getOrStartTimer then each vat's brew with the four flags), `time` (the clock's new reading), `hold` and `varbit` (the inventory's amount of an id, a varbit's value), `kegs` (CalquatDecant's
 * allKegIds and, for the given ids, isKeg and getKeg's drink), `combine` and `pour` (CalquatDecant.combineKegs and
 * pourIntoGlass of items at the given slots).
 */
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
    private static JSONArray run(JSONObject c) throws Exception {
        W.reset((JSONObject) c.get("state"));
        Player player = new Player();
        JSONArray results = new JSONArray();
        for (Object o : (JSONArray) c.get("ops")) {
            JSONObject op = (JSONObject) o;
            W.trace = new JSONArray();
            JSONObject result = new JSONObject();
            try {
                result.put("result", step(op, player));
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
        if (e instanceof ArrayIndexOutOfBoundsException) return "Index";
        if (e instanceof ClassCastException) return "Cast";
        if (e instanceof NumberFormatException) return "Number";
        if (e instanceof java.util.NoSuchElementException) return "NoSuchElement";
        return e.getClass().getName();
    }

    private static int i(JSONObject op, String key) { return ((Number) op.get(key)).intValue(); }

    private static Location loc(Object o) {
        JSONArray a = (JSONArray) o;
        return new Location(((Number) a.get(0)).intValue(), ((Number) a.get(1)).intValue(), ((Number) a.get(2)).intValue());
    }

    private static Item item(Object o) {
        JSONArray a = (JSONArray) o;
        Item it = new Item(((Number) a.get(0)).intValue());
        it.setSlot(((Number) a.get(1)).intValue());
        return it;
    }

    private static BrewGrowth growth() {
        for (Object t : W.timers) if (t instanceof BrewGrowth) return (BrewGrowth) t;
        return null;
    }

    @SuppressWarnings("unchecked")
    private static Object step(JSONObject op, Player player) throws Exception {
        switch ((String) op.get("op")) {
            case "define":
                if ("mush".equals(op.get("which"))) new AppleMushListener().defineListeners();
                else new BrewingListener().defineListeners();
                return null;
            case "use": {
                Object h = W.handlers.get("use:" + i(op, "used") + ":" + i(op, "with") + ":1");
                if (h == null) return "none";
                Location at = op.containsKey("at") ? loc(op.get("at")) : W.at();
                return ((kotlin.jvm.functions.Function3<Object, Object, Object, Boolean>) h).invoke(player, new Item(i(op, "used")), new Scenery(i(op, "with"), at));
            }
            case "interact": {
                Object h = W.handlers.get("on:" + i(op, "id") + ":1:" + ((String) op.get("option")).toLowerCase());
                if (h == null) return "none";
                return ((kotlin.jvm.functions.Function2<Object, Object, Boolean>) h).invoke(player, new Scenery(i(op, "id"), W.at()));
            }
            case "script": {
                int index = i(op, "index");
                if (index >= W.scripts.size()) return "none";
                return ((kotlin.jvm.functions.Function1<Object, Object>) W.scripts.get(index)).invoke(i(op, "stage"));
            }
            case "run": {
                BrewGrowth g = growth();
                if (g == null) return "none";
                return g.run(player);
            }
            case "kelda": {
                int n = i(op, "index");
                for (Object t : W.timers) if (t instanceof KeldaStoutGrowth && n-- == 0) return ((KeldaStoutGrowth) t).run(player);
                return "none";
            }
            case "save": {
                BrewGrowth g = growth();
                if (g == null) return "none";
                JSONObject root = new JSONObject();
                g.save(root, player);
                return root.toJSONString();
            }
            case "login": {
                BrewGrowth g = new BrewGrowth();
                g.parse((JSONObject) new JSONParser().parse((String) op.get("root")), player);
                core.api.ContentAPIKt.registerTimer(player, g);
                return null;
            }
            case "state": {
                BrewGrowth g = growth();
                if (g == null) return "none";
                JSONArray out = new JSONArray();
                for (Vat v : g.getVats()) {
                    JSONArray row = new JSONArray();
                    row.add(v.getStage().name());
                    row.add(v.getTheStuff());
                    row.add(v.getNextBrew());
                    row.add(v.getBrewingItem() == null ? null : v.getBrewingItem().name());
                    out.add(row);
                }
                return out;
            }
            case "brew": {
                JSONArray f = (JSONArray) op.get("force");
                BrewGrowth g = null;
                for (Object t : W.timers) if (t instanceof BrewGrowth) g = (BrewGrowth) t;
                if (g == null) {
                    W.emit("startTimer", "BrewGrowth");
                    g = new BrewGrowth();
                    core.api.ContentAPIKt.registerTimer(player, g);
                }
                for (Vat v : g.getVats()) v.brew((Boolean) f.get(0), (Boolean) f.get(1), (Boolean) f.get(2), (Boolean) f.get(3));
                return null;
            }
            case "hold":
                W.inventory.put(i(op, "id"), i(op, "amount"));
                return null;
            case "varbit":
                W.varbits.put(i(op, "id"), i(op, "value"));
                return null;
            case "time":
                W.state.put("now", op.get("now"));
                return null;
            case "kegs": {
                JSONObject out = new JSONObject();
                JSONArray all = new JSONArray();
                for (int id : CalquatDecant.INSTANCE.getAllKegIds()) all.add(id);
                out.put("all", all);
                JSONArray rows = new JSONArray();
                for (Object id : (JSONArray) op.get("ids")) {
                    int k = ((Number) id).intValue();
                    JSONArray row = new JSONArray();
                    row.add(k);
                    row.add(CalquatDecant.INSTANCE.isKeg(k));
                    kotlin.Pair<?, ?> p = CalquatDecant.INSTANCE.getKeg(k);
                    row.add(p == null ? null : ((Enum<?>) p.getFirst()).name());
                    rows.add(row);
                }
                out.put("ids", rows);
                return out;
            }
            case "combine":
                return CalquatDecant.INSTANCE.combineKegs(player, item(op.get("used")), item(op.get("with")));
            case "pour":
                return CalquatDecant.INSTANCE.pourIntoGlass(player, item(op.get("glass")), item(op.get("keg")));
            default:
                throw new IllegalStateException("unknown op " + op.get("op"));
        }
    }
}
