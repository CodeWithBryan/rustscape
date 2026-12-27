package core.game.component;

/** Adapter: a component id and its close event (kept by the driver). Not a port. */
public class Component {
    public final int id; public CloseEvent closeEvent;
    public Component(int id) { this.id = id; }
    public Component setCloseEvent(CloseEvent e) { closeEvent = e; return this; }
}
