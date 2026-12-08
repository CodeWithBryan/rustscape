package core.game.node.entity.player;
import core.game.node.entity.Entity;
import oracle.W;
// The owner: its attributes (the case's in-cutscene and wolf-dial) and its packet dispatch.
public class Player extends Entity {
    public final java.util.Map<String, Object> attributes = new java.util.HashMap<>();
    @SuppressWarnings("unchecked")
    public <T> T getAttribute(String name, T fail) { Object v = attributes.get(name); return v == null ? fail : (T) v; }
    public Dispatch getPacketDispatch() { return new Dispatch(this); }
    public static final class Dispatch {
        private final Player p;
        Dispatch(Player p) { this.p = p; }
        public void sendMessage(String text) { W.emit("message", p.key, text); }
    }
}
