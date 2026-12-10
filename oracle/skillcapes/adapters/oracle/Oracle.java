package oracle;

import content.global.skill.skillcapeperks.Skillcape;
import content.global.skill.skillcapeperks.SkillcapeEquipmentPlugin;
import content.global.skill.skillcapeperks.SkillcapeOperatePlugin;
import content.global.skill.skillcapeperks.SkillcapePerks;
import core.cache.def.impl.ItemDefinition;
import core.game.container.Container;
import core.game.node.entity.player.Player;
import core.game.node.item.Item;
import java.io.BufferedReader;
import java.io.InputStreamReader;
import java.io.PrintStream;
import java.nio.charset.StandardCharsets;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;
import org.json.simple.parser.JSONParser;

/** Drives the unmodified skillcape sources over the recording world, one JSON case per line. */
public final class Oracle {
    private static final Player PLAYER = new Player();
    private static SkillcapeOperatePlugin operate;

    public static void main(String[] args) throws Throwable {
        JSONParser parser = new JSONParser();
        W.trace = new JSONArray();
        new SkillcapeEquipmentPlugin().defineListeners();
        operate = new SkillcapeOperatePlugin();
        operate.newInstance(null);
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
        return e.getClass().getName();
    }

    private static int num(JSONObject op, String key) { return ((Number) op.get(key)).intValue(); }

    @SuppressWarnings("unchecked")
    private static JSONArray ints(int[] ids) {
        JSONArray all = new JSONArray();
        for (int id : ids) all.add(id);
        return all;
    }

    @SuppressWarnings("unchecked")
    private static Object step(JSONObject op) {
        String kind = (String) op.get("op");
        switch (kind) {
            case "registrations": {
                JSONObject all = new JSONObject();
                all.put("equip", ints(W.equipIds));
                all.put("unequip", ints(W.unequipIds));
                JSONArray ids = new JSONArray();
                for (int id : new java.util.ArrayList<>(W.operateIds)) {
                    if (ItemDefinition.forId(id).getHandlers().get("option:operate") != operate) throw new IllegalStateException("handler");
                    ids.add(id);
                }
                all.put("operate", ids);
                W.operateIds.clear();
                return all;
            }
            case "tables": {
                JSONObject all = new JSONObject();
                all.put("skillcapes", ints(core.game.global.Skillcape.SKILLCAPES));
                JSONArray perks = new JSONArray();
                for (SkillcapePerks p : SkillcapePerks.values()) {
                    JSONArray row = new JSONArray();
                    row.add(p.name()); row.add(p.getAttribute());
                    perks.add(row);
                }
                all.put("perks", perks);
                JSONArray capes = new JSONArray();
                for (Skillcape s : Skillcape.values()) {
                    JSONArray row = new JSONArray();
                    row.add(s.name()); row.add(SkillcapePerks.Companion.forSkillcape(s).name());
                    capes.add(row);
                }
                all.put("capes", capes);
                return all;
            }
            case "forId":
                return Skillcape.forId(num(op, "id")).name();
            case "capeIndex":
                return core.game.global.Skillcape.getCapeIndex(new Item(num(op, "id")));
            case "trimmed":
                return core.game.global.Skillcape.getTrimmed(num(op, "skill")).getId();
            case "isMaster":
                return core.game.global.Skillcape.isMaster(PLAYER, num(op, "skill"));
            case "items": {
                JSONArray all = new JSONArray();
                for (Item item : core.game.global.Skillcape.getItems(PLAYER, num(op, "skill"))) {
                    JSONArray pair = new JSONArray();
                    pair.add(item.getId()); pair.add(item.getAmount());
                    all.add(pair);
                }
                return all;
            }
            case "purchase":
                return core.game.global.Skillcape.purchase(PLAYER, num(op, "skill"));
            case "trim":
                core.game.global.Skillcape.trim(PLAYER);
                return null;
            case "isActive":
                return SkillcapePerks.isActive(SkillcapePerks.valueOf((String) op.get("perk")), PLAYER);
            case "activate":
                SkillcapePerks.valueOf((String) op.get("perk")).activate(PLAYER);
                return null;
            case "deactivate":
                SkillcapePerks.valueOf((String) op.get("perk")).deactivate(PLAYER);
                return null;
            case "operate":
                SkillcapePerks.valueOf((String) op.get("perk")).operate(PLAYER);
                return null;
            case "operateOption":
                return operate.handle(PLAYER, new Item(num(op, "id")), "operate");
            case "equip":
                return W.equip.invoke(PLAYER, new Item(num(op, "id")));
            case "unequip":
                return W.unequip.invoke(PLAYER, new Item(num(op, "id")));
            case "update": {
                // The container's slot holds the case's declared cape (or nothing).
                Object cape = op.get("cape");
                Container c = new Container("equipment") {
                    @Override public Item get(int slot) {
                        W.emit("get", slot);
                        return cape == null ? null : new Item(((Number) cape).intValue());
                    }
                };
                SkillcapeEquipmentPlugin.updateCapePerks(PLAYER, c, num(op, "slot"));
                return null;
            }
            case "set":
                W.state.putAll((JSONObject) copy(op.get("state")));
                return null;
            case "state":
                return copy(W.state);
            default:
                throw new IllegalArgumentException(kind);
        }
    }

    /** A deep copy through the JSON text, so a case never shares state. */
    private static Object copy(Object value) {
        try {
            return new JSONParser().parse(JSONObject.toJSONString(java.util.Collections.singletonMap("v", value)).replaceFirst("^\\{\"v\":", "").replaceFirst("\\}$", ""));
        } catch (org.json.simple.parser.ParseException e) {
            throw new IllegalStateException(e);
        }
    }
}
