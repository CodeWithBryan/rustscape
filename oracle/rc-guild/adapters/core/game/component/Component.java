package core.game.component;

/** Adapter: a component's id. */
public class Component {
    private final int id;

    public Component(int id) {
        this.id = id;
    }

    public int getId() {
        return id;
    }
}
