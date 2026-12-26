package core.game.component;

/** Adapter: a component by id. Not a port. */
public class Component {
    private final int id;
    public Component(int id) { this.id = id; }
    public int getId() { return id; }
}
