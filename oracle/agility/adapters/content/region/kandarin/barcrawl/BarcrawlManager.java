package content.region.kandarin.barcrawl;
import core.game.node.entity.player.Player;
// The player's barcrawl: isFinished and isStarted answer the case's declared "barcrawl" pair; every call is recorded.
public final class BarcrawlManager {
    public static final Integer BARCRAWL_CARD = 455;
    private static final BarcrawlManager INSTANCE = new BarcrawlManager();
    public static BarcrawlManager getInstance(Player player) { return INSTANCE; }
    private static boolean declared(int index) {
        return Boolean.TRUE.equals(((org.json.simple.JSONArray) oracle.W.state.get("barcrawl")).get(index));
    }
    public boolean isFinished() { oracle.W.emit("barcrawl_finished"); return declared(0); }
    public boolean isStarted() { oracle.W.emit("barcrawl_started"); return declared(1); }
    public void setStarted(boolean started) { oracle.W.emit("barcrawl_set_started", started); }
    public void read() { oracle.W.emit("barcrawl_read"); }
    public void reset() { oracle.W.emit("barcrawl_reset"); }
    public boolean hasCard() { oracle.W.emit("barcrawl_has_card"); return false; }
}
