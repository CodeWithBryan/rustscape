package core.game.component;
/** Adapter: an interface id (Component(id)); the dialogue helpers answer null. */
public final class Component {
    private final int id;
    public Component(int id) { this.id = id; }
    public int getId() { return id; }
}
