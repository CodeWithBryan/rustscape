package core.net.packet;
import core.net.packet.context.MinimapStateContext;
import oracle.W;
/** Adapter: the minimap state recorded. */
public final class PacketRepository {
    @SuppressWarnings("rawtypes")
    public static void send(Class<? extends OutgoingPacket> clazz, Context context) {
        W.emit("minimapState", ((MinimapStateContext) context).getState());
    }
}
