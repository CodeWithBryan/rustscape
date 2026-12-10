package core.cache.def.impl;

import core.api.EquipmentSlot;
import core.game.node.entity.player.Player;
import core.game.container.Container;
import core.game.node.item.Item;
import core.game.world.GameWorld;
import core.game.system.config.ItemConfigParser;
import java.util.Arrays;
import java.util.HashSet;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;
import org.rs09.consts.Items;
import oracle.W;

import static core.api.ContentAPIKt.equipSlot;

/**
 * Adapter: an item definition of the case's declared catalog (its equipment slot configuration, its options and its
 * bonuses), with canEnterEntrana, isAllowedOnEntrana, hasAction and the two id sets spliced verbatim.
 */
public final class ItemDefinition {
    private final int id;
    private final String[] options;
    private ItemDefinition(int id) {
        this.id = id;
        JSONObject item = W.item(id);
        JSONArray actions = item == null ? null : (JSONArray) item.get("actions");
        if (actions == null) {
            options = null;
        } else {
            options = new String[actions.size()];
            for (int i = 0; i < options.length; i++) options[i] = (String) actions.get(i);
        }
    }
    public static ItemDefinition forId(int id) { return new ItemDefinition(id); }
    public int getId() { return id; }

    /** The declared configuration: the equipment slot (absent: the default) and the bonuses (absent: null). */
    @SuppressWarnings("unchecked")
    public <V> V getConfiguration(String key, V fail) {
        W.emit("config", id, key);
        JSONObject item = W.item(id);
        Object value = item == null ? null : item.get(key);
        if (value == null) return fail;
        if (value instanceof JSONArray) {
            JSONArray a = (JSONArray) value;
            int[] ints = new int[a.size()];
            for (int i = 0; i < ints.length; i++) ints[i] = ((Number) a.get(i)).intValue();
            return (V) ints;
        }
        return (V) Integer.valueOf(((Number) value).intValue());
    }
    public <V> V getConfiguration(String key) { return getConfiguration(key, null); }

    /* CAN_ENTER_ENTRANA */

    /* ALLOWED_ITEMS */

    /* BANNED_ITEMS */

    /* IS_ALLOWED_ON_ENTRANA */

    /* HAS_ACTION */
}
