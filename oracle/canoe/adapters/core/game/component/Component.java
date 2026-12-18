package core.game.component;

/** Adapter: a component of the case: only its id is read. */
public class Component {
    private final int id;

    public Component(int id) {
        this.id = id;
    }

    public int getId() {
        return id;
    }
}
