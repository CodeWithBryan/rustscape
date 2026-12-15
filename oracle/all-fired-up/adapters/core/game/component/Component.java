package core.game.component;

/** Adapter: an interface id. */
public class Component {
    public final int id;
    public Component(int id) { this.id = id; }
    public int getId() { return id; }
}
