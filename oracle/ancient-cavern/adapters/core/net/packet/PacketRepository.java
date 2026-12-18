package core.net.packet;

import oracle.W;

/** Adapter: send(MinimapState, MinimapStateContext) is recorded as the context's player and state. */
public final class PacketRepository {
    public static void send(Class<?> clazz, Object context) {
        core.net.packet.context.MinimapStateContext m = (core.net.packet.context.MinimapStateContext) context;
        W.emit("minimap_state", m.getPlayer().name, m.getState());
    }
}
