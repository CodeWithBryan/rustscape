package content.data.skill;

/** Adapter: SkillingTool.getPickaxe(player), recorded "pickaxe", answered from the case's "pickaxe" ([id, animation] or absent). Not a port. */
public final class SkillingTool {
    public final int id;
    public final core.game.world.update.flag.context.Animation animation;
    SkillingTool(int id, int anim) { this.id = id; this.animation = new core.game.world.update.flag.context.Animation(anim); }
    public static SkillingTool getPickaxe(core.game.node.entity.player.Player p) {
        oracle.W.emit("pickaxe");
        org.json.simple.JSONArray t = (org.json.simple.JSONArray) oracle.W.get("pickaxe");
        return t == null ? null : new SkillingTool(((Number) t.get(0)).intValue(), ((Number) t.get(1)).intValue());
    }
}
