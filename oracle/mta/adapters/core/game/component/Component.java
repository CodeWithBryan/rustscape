package core.game.component;
/** Adapter: an id with its close event and plugin. */
public class Component {
    public final int id; public CloseEvent closeEvent; public ComponentPlugin plugin;
    public Component(int id) { this.id = id; }
    public int getId() { return id; }
    public Component setCloseEvent(CloseEvent e) { closeEvent = e; return this; }
    public void setPlugin(ComponentPlugin p) { plugin = p; }
}
