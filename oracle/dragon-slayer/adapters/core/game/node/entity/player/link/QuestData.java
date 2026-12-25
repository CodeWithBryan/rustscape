package core.game.node.entity.player.link;
import core.game.node.entity.player.Player;
import oracle.W;
import org.json.simple.JSONArray;
/**
 * Adapter: the saved quest data's Dragon Slayer members over the case's "ds" (nine flags) and "planks": each call
 * recorded, the name mapping the original QuestData's text (an unknown name reads and writes the ninth flag; the
 * item reads fall back to the first). getDragonSlayerItems hands out the player's own array, which the driver reads
 * back after each operation.
 */
public final class QuestData {
    private final Player player;
    private boolean[] dragonSlayer;
    public QuestData(Player player) { this.player = player; }
    private boolean[] flags() {
        if (dragonSlayer == null) {
            dragonSlayer = new boolean[9];
            JSONArray a = (JSONArray) W.player(player.index).get("ds");
            if (a != null) for (int i = 0; i < 9; i++) dragonSlayer[i] = Boolean.TRUE.equals(a.get(i));
        }
        return dragonSlayer;
    }
    @SuppressWarnings("unchecked")
    public JSONArray snapshot() {
        JSONArray a = new JSONArray();
        for (boolean b : flags()) a.add(b);
        return a;
    }
    public boolean[] getDragonSlayerItems() { W.emit("dsItems", player.index); return flags(); }
    public boolean getDragonSlayerItem(String name) {
        W.emit("dsItem", player.index, name);
        boolean[] dragonSlayer = flags();
        return name == "lobster" ? dragonSlayer[0] : name == "wizard" ? dragonSlayer[3] : name == "silk" ? dragonSlayer[2] : name == "bowl" ? dragonSlayer[1] : dragonSlayer[0];
    }
    public boolean getDragonSlayerAttribute(String name) {
        W.emit("dsAttribute", player.index, name);
        boolean[] dragonSlayer = flags();
        return name == "ship" ? dragonSlayer[4] : name == "memorized" ? dragonSlayer[5] : name == "repaired" ? dragonSlayer[6] : name == "ned" ? dragonSlayer[7] : name == "poured" ? dragonSlayer[8] : dragonSlayer[8];
    }
    public void setDragonSlayerAttribute(String name, boolean value) {
        W.emit("setDsAttribute", player.index, name, value);
        boolean[] dragonSlayer = flags();
        dragonSlayer[(name == "ship" ? 4 : name == "memorized" ? 5 : name == "repaired" ? 6 : name == "ned" ? 7 : name == "poured" ? 8 : 8)] = value;
    }
    public int getDragonSlayerPlanks() {
        W.emit("dsPlanks", player.index);
        Object v = W.player(player.index).get("planks");
        return v == null ? 0 : ((Number) v).intValue();
    }
    @SuppressWarnings("unchecked")
    public void setDragonSlayerPlanks(int i) {
        W.emit("setDsPlanks", player.index, i);
        W.player(player.index).put("planks", (long) i);
    }
}
