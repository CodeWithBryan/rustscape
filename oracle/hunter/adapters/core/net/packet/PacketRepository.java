package core.net.packet;
import oracle.W;
/** Adapter: a sent packet is recorded (the minimap state's context gives its state). */
public final class PacketRepository {
    public static void send(Class<?> clazz, Object context) {
        if (context instanceof core.net.packet.context.MinimapStateContext) {
            W.emit("minimapState", ((core.net.packet.context.MinimapStateContext) context).getState());
            return;
        }
        W.emit("packet", clazz.getSimpleName());
    }
}
