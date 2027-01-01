package core.net.packet;
import core.net.packet.context.CameraContext;
import core.net.packet.context.MinimapStateContext;
/** Adapter: the camera and minimap packets are recorded with their contexts' values. */
public final class PacketRepository {
    public static void send(Class<?> packet, Object context) {
        if (context instanceof CameraContext) {
            CameraContext c = (CameraContext) context;
            oracle.W.emit("camera", packet.getSimpleName(), c.type.name(), c.x, c.y, c.height, c.speed, c.zoomSpeed);
        } else if (context instanceof MinimapStateContext) {
            oracle.W.emit("minimap", packet.getSimpleName(), ((MinimapStateContext) context).state);
        } else {
            throw new UnsupportedOperationException("not modelled");
        }
    }
}
