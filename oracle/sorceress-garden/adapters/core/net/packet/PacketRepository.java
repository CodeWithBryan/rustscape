package core.net.packet;
import core.net.packet.context.MinimapStateContext;
import oracle.W;
/** Adapter: send(MinimapState.class, context) recorded with the player and the state. */
public final class PacketRepository {
    public static void send(Class<?> clazz, Object context) {
        MinimapStateContext c = (MinimapStateContext) context;
        W.emit("minimapState", c.player.index, c.state);
    }
}
