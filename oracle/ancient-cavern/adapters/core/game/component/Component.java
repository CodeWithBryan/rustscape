package core.game.component;

/** Adapter: a component's id and its close event. */
public class Component {
    private final int id;
    private CloseEvent closeEvent;

    public Component(int id) {
        this.id = id;
    }

    public int getId() {
        return id;
    }

    public Component setCloseEvent(CloseEvent event) {
        this.closeEvent = event;
        return this;
    }

    public CloseEvent getCloseEvent() {
        return closeEvent;
    }
}
