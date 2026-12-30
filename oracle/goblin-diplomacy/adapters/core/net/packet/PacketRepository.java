package core.net.packet;
import core.net.packet.context.CameraContext;
/** Adapter: the camera packet is recorded with its context's values. */
public final class PacketRepository {
    public static void send(Class<?> packet, Object context) {
        if (context instanceof CameraContext) {
            CameraContext c = (CameraContext) context;
            oracle.W.emit("camera", packet.getSimpleName(), c.type.name(), c.x, c.y, c.height, c.speed, c.zoomSpeed);
        } else {
            throw new UnsupportedOperationException("not modelled");
        }
    }
}
