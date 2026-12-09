package content.data.consumables;
import core.game.consumable.Consumable;
import core.game.consumable.Potion;
import oracle.W;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;
/** Adapter: the constants the share spells name and a few others; the case's "consumables" says which one an id is, with its ids, or "FOOD". */
public enum Consumables {
    RESTORE, SUPER_RESTO, PRAYER, ENERGY, SUPER_ENERGY, ATTACK, STRENGTH, SUPER_ATTACK, ZAMORAK, SARADOMIN, FOOD;
    private Consumable consumable;
    private Object built;
    public Consumable getConsumable() {
        JSONObject spec = (JSONObject) ((JSONObject) W.state.get("potions")).get(name());
        if (built != W.state) {
            built = W.state;
            if (this == FOOD) consumable = new Consumable();
            else {
                JSONArray a = (JSONArray) spec.get("ids");
                int[] ids = new int[a.size()];
                for (int i = 0; i < ids.length; i++) ids[i] = ((Number) a.get(i)).intValue();
                consumable = new Potion(ids, name());
            }
        }
        return consumable;
    }
    public static Consumables getConsumableById(int id) {
        W.emit("consumable", id);
        Object name = ((JSONObject) W.state.get("consumables")).get(Integer.toString(id));
        return name == null ? null : valueOf((String) name);
    }
}
