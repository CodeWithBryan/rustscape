package content.global.skill.cooking;
import oracle.W;
// CookableItems.forId(id): recorded; a row with the case's "cookLevels" level, else null.
public final class CookableItems {
    public final int level;
    private CookableItems(int level) { this.level = level; }
    public static CookableItems forId(int id) {
        W.emit("cook_level", id);
        Object v = W.state.get("cookLevels");
        Object l = v == null ? null : ((org.json.simple.JSONObject) v).get(String.valueOf(id));
        return l == null ? null : new CookableItems(((Number) l).intValue());
    }
}
