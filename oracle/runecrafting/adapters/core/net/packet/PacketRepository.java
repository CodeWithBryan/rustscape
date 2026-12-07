package core.net.packet;
import core.net.packet.context.MinimapStateContext;
import oracle.W;
/** Adapter: records the minimap state packet. */
public final class PacketRepository {
    public static void send(Class<?> type, Object context) {
        W.emit("minimapState", ((MinimapStateContext) context).getState());
    }
}
