package oracle;

import core.cache.def.impl.ItemDefinition;
import core.game.container.impl.EquipmentContainer;
import core.game.node.entity.Entity;
import core.game.node.entity.impl.Properties;
import core.game.node.entity.npc.NPC;
import core.game.node.entity.player.Player;
import core.game.node.item.Item;
import core.game.system.config.ItemConfigParser;
import core.game.system.config.NPCConfigParser;
import core.game.world.update.flag.context.Animation;
import core.game.world.update.flag.context.Priority;
import java.io.BufferedReader;
import java.io.InputStreamReader;
import java.io.OutputStreamWriter;
import java.io.PrintWriter;
import java.nio.charset.StandardCharsets;
import org.json.simple.JSONObject;
import org.json.simple.JSONValue;

/**
 * Runs the unchanged Properties.updateDefenceAnimation over each case: an NPC
 * with its definition's configuration, or a player with a shield and a weapon
 * slot. Records the field afterwards (id, delay, priority and which object it
 * is) and the exception class.
 */
public final class DefenceAnimationOracle {
    public static void main(String[] args) throws Exception {
        BufferedReader in = new BufferedReader(new InputStreamReader(System.in, StandardCharsets.UTF_8));
        PrintWriter out = new PrintWriter(new OutputStreamWriter(System.out, StandardCharsets.UTF_8));
        String line;
        while ((line = in.readLine()) != null) {
            if (line.isEmpty()) {
                continue;
            }
            JSONObject row = (JSONObject) JSONValue.parse(line);
            out.println(JSONValue.toJSONString(evaluate(row)));
        }
        out.flush();
    }

    /** A configuration value: null, a String, or a new Animation. */
    static Object config(Object value) {
        if (value instanceof JSONObject) {
            return animation((JSONObject) value);
        }
        return value;
    }

    static Animation animation(JSONObject value) {
        return new Animation(
                ((Number) value.get("id")).intValue(),
                ((Number) value.get("delay")).intValue(),
                Priority.valueOf((String) value.get("priority")));
    }

    /** Fills a slot of the equipment; answers the configured object, if any. */
    static Object slot(EquipmentContainer equipment, int index, JSONObject slot) {
        if (!(Boolean) slot.get("item")) {
            return null;
        }
        if (!(Boolean) slot.get("definition")) {
            equipment.replace(new Item(null), index);
            return null;
        }
        ItemDefinition definition = new ItemDefinition();
        Object value = config(slot.get("config"));
        if (value != null) {
            definition.handlers.put(ItemConfigParser.DEFENCE_ANIMATION, value);
        }
        equipment.replace(new Item(definition), index);
        return value;
    }

    @SuppressWarnings("unchecked")
    static JSONObject evaluate(JSONObject row) {
        Entity entity;
        Object npc = null;
        Object shield = null;
        Object weapon = null;
        if ("npc".equals(row.get("kind"))) {
            NPC n = new NPC();
            npc = config(row.get("npc"));
            if (npc != null) {
                n.getDefinition().handlers.put(NPCConfigParser.DEFENCE_ANIMATION, npc);
            }
            entity = n;
        } else {
            Player p = new Player();
            shield = slot(p.getEquipment(), EquipmentContainer.SLOT_SHIELD, (JSONObject) row.get("shield"));
            weapon = slot(p.getEquipment(), EquipmentContainer.SLOT_WEAPON, (JSONObject) row.get("weapon"));
            entity = p;
        }
        Properties properties = new Properties(entity);
        Object initial = row.get("initial");
        if (initial == null) {
            properties.setDefenceAnimation(null);
        } else if (initial instanceof JSONObject) {
            properties.setDefenceAnimation(animation((JSONObject) initial));
        }
        Animation before = properties.getDefenceAnimation();
        JSONObject expected = new JSONObject();
        try {
            properties.updateDefenceAnimation();
            expected.put("error", null);
        } catch (Exception e) {
            expected.put("error", e.getClass().getSimpleName());
        }
        Animation after = properties.getDefenceAnimation();
        if (after == null) {
            expected.put("animation", null);
        } else {
            JSONObject a = new JSONObject();
            a.put("id", after.id);
            a.put("delay", after.delay);
            a.put("priority", after.priority == null ? null : after.priority.name());
            String same;
            if (after == before) {
                same = "initial";
            } else if (after == npc) {
                same = "npc";
            } else if (after == shield) {
                same = "shield";
            } else if (after == weapon) {
                same = "weapon";
            } else {
                same = "new";
            }
            a.put("same", same);
            expected.put("animation", a);
        }
        JSONObject output = new JSONObject();
        output.putAll(row);
        output.put("expected", expected);
        return output;
    }
}
