package core.net;
import java.nio.ByteBuffer;
import java.util.ArrayList;
import java.util.List;
/** Records what AccountRegister queues. No socket. */
public final class IoSession {
    public final List<byte[]> queued = new ArrayList<byte[]>();
    public void queue(ByteBuffer buffer) {
        byte[] bytes = new byte[buffer.remaining()];
        buffer.get(bytes);
        queued.add(bytes);
    }
}
