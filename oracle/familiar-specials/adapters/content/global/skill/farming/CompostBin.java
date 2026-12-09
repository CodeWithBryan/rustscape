package content.global.skill.farming;
import core.game.node.item.Item;
import oracle.W;
import org.json.simple.JSONObject;
// A compost bin: its getters answer from the case's "bin" (unrecorded); addItem and close are recorded.
public final class CompostBin {
    private static boolean get(String name) { Object v = ((JSONObject) W.state.get("bin")).get(name); return v != null && (Boolean) v; }
    public boolean isFinished() { return get("finished"); }
    public boolean isFull() { return get("full"); }
    public boolean isClosed() { return get("closed"); }
    public void addItem(Item item) { W.emit("bin_add", item.getId(), item.getAmount()); }
    public void close() { W.emit("bin_close"); }
}
