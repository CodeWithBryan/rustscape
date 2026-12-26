// Compile-only stand-in for PacketRepository (GDiplomacyCutscene.open's camera packets).
package core.net.packet;
public final class PacketRepository {
 public static void send(Class<?> clazz,Object context){throw new IllegalStateException("PacketRepository.send");}
}
