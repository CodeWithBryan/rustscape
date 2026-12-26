package core.game.node.entity.player.link;

import oracle.W;

/** Adapter: the two packets SeerLockInterfaceListener sends, recorded. Not a port. */
public class PacketDispatch {
    public void sendVarcUpdate(int index, int value) { W.emit("varc", index, value); }
    public void sendIfaceSettings(int settingsHash, int childId, int interfaceId, int offset, int length) {
        W.emit("ifaceSettings", settingsHash, childId, interfaceId, offset, length);
    }
}
