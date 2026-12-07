package core.net.packet;
// send is recorded with the packet's class and its context.
public final class PacketRepository {
    public static void send(Class<?> clazz, Object context) {
        oracle.W.emit("packet", clazz.getSimpleName(), oracle.W.describeContext(context));
    }
}
