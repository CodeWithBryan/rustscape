package core.api;
import core.game.node.entity.player.Player;
/** Adapter: ContentAPI's varp and varbit calls are recorded; getVarp answers the case's "varps" (absent: 0) and setVarp
 * writes it. */
public final class ContentAPIKt {
    private static org.json.simple.JSONObject varps() {
        org.json.simple.JSONObject v = (org.json.simple.JSONObject) oracle.W.state.get("varps");
        if (v == null) { v = new org.json.simple.JSONObject(); put(v); }
        return v;
    }
    @SuppressWarnings("unchecked")
    private static void put(org.json.simple.JSONObject v) { oracle.W.state.put("varps", v); }
    public static int getVarp(Player player, int varp) {
        oracle.W.emit("getVarp", oracle.W.label(player), varp);
        Object v = varps().get(String.valueOf(varp));
        return v == null ? 0 : ((Number) v).intValue();
    }
    @SuppressWarnings("unchecked")
    public static void setVarp(Player player, int varp, int value) { setVarp(player, varp, value, false); }
    @SuppressWarnings("unchecked")
    public static void setVarp(Player player, int varp, int value, boolean save) {
        oracle.W.emit("setVarp", oracle.W.label(player), varp, value, save);
        varps().put(String.valueOf(varp), (long) value);
    }
    public static void setVarbit(Player player, int varbit, int value, boolean save) {
        oracle.W.emit("setVarbit", oracle.W.label(player), varbit, value, save);
    }
}
