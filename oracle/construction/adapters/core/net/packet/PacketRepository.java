package core.net.packet;

/** Adapter: PacketRepository.send; this corpus writes no packet. */
public final class PacketRepository {
    public static void send(Class<?> c, Object context) { throw oracle.W.unreached("PacketRepository.send"); }
}
