package core.net.packet;
import core.net.packet.context.CameraContext;
import oracle.W;
public final class PacketRepository {
    public static void send(Class<?> clazz, CameraContext c) { W.emit("camera", c.player.getName(), c.type.name(), c.x, c.y, c.height, c.speed, c.zoom); }
}
