package core.game.component;

/** Adapter: a component by id. */
public class Component {
    private final int id;
    public Component(int id) { this.id = id; }
    public int getId() { return id; }
}
