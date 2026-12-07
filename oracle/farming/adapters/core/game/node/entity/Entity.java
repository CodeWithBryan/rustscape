package core.game.node.entity;

/** Adapter: the pulse manager records what is run. */
public class Entity extends core.game.node.Node {
    private final oracle.W.Pulses pulses = new oracle.W.Pulses();
    @Override public int getId() { return 0; }
    public oracle.W.Pulses getPulseManager() { return pulses; }
}
