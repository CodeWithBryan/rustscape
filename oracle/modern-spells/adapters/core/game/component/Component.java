package core.game.component;
/** Adapter: a component's id; a close event is kept on the object (the sources' new Component is never opened). */
public final class Component {
    private final int id; private CloseEvent close;
    public Component(int id) { this.id = id; }
    public int getId() { return id; }
    public Component setCloseEvent(CloseEvent close) { this.close = close; return this; }
}
