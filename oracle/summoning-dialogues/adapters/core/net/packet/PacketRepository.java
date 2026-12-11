package core.net.packet;
import core.net.packet.context.CameraContext;
import oracle.W;
/** send(CameraViewPacket, context) is recorded with the context's fields. */
public final class PacketRepository {
    public static void send(Class<?> packet, Context context) {
        CameraContext c = (CameraContext) context;
        W.emit("camera", "@" + c.player.key, c.type.name(), c.x, c.y, c.height, c.speed, c.zoomSpeed);
    }
}
