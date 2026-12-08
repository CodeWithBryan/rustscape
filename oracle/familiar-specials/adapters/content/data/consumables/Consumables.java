package content.data.consumables;
import oracle.W;
// getConsumableById(id): recorded; an entry for the case's "consumables" ids, else null.
public final class Consumables {
    public static Consumables getConsumableById(int id) {
        W.emit("consumable", id);
        Object v = W.state.get("consumables");
        return v != null && ((org.json.simple.JSONArray) v).contains((long) id) ? new Consumables() : null;
    }
    public core.game.consumable.Consumable getConsumable() { return W.flag("nullConsumable") ? null : new core.game.consumable.Consumable(); }
}
