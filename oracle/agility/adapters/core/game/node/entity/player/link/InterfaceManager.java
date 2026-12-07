package core.game.node.entity.player.link;
import core.game.component.Component;
// Every member the grapples call is recorded; getSingleTab is the case's "single_tab".
public final class InterfaceManager {
    public Component getSingleTab() {
        oracle.W.emit("single_tab");
        Object id = oracle.W.state.get("single_tab");
        return id == null ? null : new Component(((Number) id).intValue());
    }
    public void openOverlay(Component component) { oracle.W.emit("open_overlay", component.getId()); }
    public void removeTabs(int... tabs) {
        org.json.simple.JSONArray all = new org.json.simple.JSONArray();
        for (int t : tabs) all.add(t);
        oracle.W.emit("remove_tabs", all);
    }
    public void closeOverlay() { oracle.W.emit("close_overlay_manager"); }
    public void restoreTabs() { oracle.W.emit("restore_tabs"); }
    public void openTab(Component component) { oracle.W.emit("open_tab", component.getId()); }
}
