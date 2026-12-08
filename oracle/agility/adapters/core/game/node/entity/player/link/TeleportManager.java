package core.game.node.entity.player.link;
// The teleport type constant ContentAPI teleport takes.
public class TeleportManager {
    /* WILDY_TELEPORT */
    private final Object entity;
    public TeleportManager(Object entity) { this.entity = entity; }
    public boolean send(core.game.world.map.Location location, TeleportType type, int teleportType) {
        oracle.W.emit("teleporter_send", oracle.W.label(entity), oracle.W.loc(location), type.name(), teleportType);
        return true;
    }
    public enum TeleportType { NORMAL, ANCIENT, LUNAR, TELE_OTHER, TELETABS, HOME, OBELISK, CABBAGE, ECTOPHIAL, PURO_PURO,
        RANDOM_EVENT_OLD, MINIGAME, INSTANT, FAIRY_RING, SPIRIT_TREE, PHARAOH_SCEPTRE, ENTRANA_MAGIC_DOOR, CHRISTMAS }
}
